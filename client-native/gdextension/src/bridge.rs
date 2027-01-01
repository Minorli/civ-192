//! Godot 4 `Civ192NetBridge` node exposing the non-blocking binary WebSocket
//! session and 60-144 FPS interpolated sky telemetry to GDScript.

#![allow(clippy::result_large_err)]

use godot::prelude::*;
use protocol_wire::{
    AtmosphericSnowPhase, CalendarForecastSnapshot, CatastropheKind, CircuitEvalSummary,
    CivilizationTechEra, EpochEventNotice, EraClassification, PerturbationKind, PolarizationState,
    ServerFrame, SettlementStateSnapshot, format_civ_label,
};

use crate::interpolator::{InterpolatedSkyFrame, SkyInterpolator};
use crate::session::{
    NetworkSession, SessionConfig, SessionEvent, build_build_exodus_ships_command,
    build_dehydrate_command, build_engrave_monolith_command, build_excavate_monolith_command,
    build_ignite_exodus_fleet_command, build_micro_perturbation_command,
    build_qin1_full_adder_command, build_qin1_gate_circuit_command, build_rehydrate_command,
    build_run_ephemeris_forecast_command, build_upgrade_vault_command,
};

/// Maps a server topocentric ENU vector `[east, north, up]` into Godot's right-handed
/// Y-up world coordinates `[+X = east, +Y = up, -Z = north]`.
#[inline]
pub fn enu_to_godot_xyz(enu: [f32; 3]) -> [f32; 3] {
    [enu[0], enu[2], -enu[1]]
}

/// Converts a server ENU vector `[east, north, up]` into a Godot `Vector3` (`+X=East, +Y=Up, -Z=North`).
#[inline]
pub fn enu_to_godot_vec3(enu: [f32; 3]) -> Vector3 {
    let g = enu_to_godot_xyz(enu);
    Vector3::new(g[0], g[1], g[2])
}

struct PendingCommandAck {
    client_seq: u64,
    accepted: bool,
    code: String,
    message: String,
    circuit_eval: Option<CircuitEvalSummary>,
    calendar_forecast: Option<CalendarForecastSnapshot>,
}

#[derive(GodotClass)]
#[class(base=Node)]
pub struct Civ192NetBridge {
    base: Base<Node>,
    session: Option<NetworkSession>,
    interpolator: SkyInterpolator,
    current_civ_label: String,
    current_epoch_id: u64,
    epoch_wiped_since_client: bool,
    last_wakeup_chronicle: Option<String>,
    last_pioneer_greeting: Option<String>,
    exodus_ships_completed: u16,
    exodus_fleet_ignited: bool,
    pending_epoch_events: Vec<EpochEventNotice>,
    pending_command_acks: Vec<PendingCommandAck>,
    latest_settlements: Vec<SettlementStateSnapshot>,
    connection_state: String,
    last_error: String,
    default_settlement_id: String,
}

#[godot_api]
impl INode for Civ192NetBridge {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            session: None,
            interpolator: SkyInterpolator::new(),
            current_civ_label: format_civ_label(0),
            current_epoch_id: 0,
            epoch_wiped_since_client: false,
            last_wakeup_chronicle: None,
            last_pioneer_greeting: None,
            exodus_ships_completed: 0,
            exodus_fleet_ignited: false,
            pending_epoch_events: Vec::new(),
            pending_command_acks: Vec::new(),
            latest_settlements: Vec::new(),
            connection_state: "DISCONNECTED".to_string(),
            last_error: String::new(),
            default_settlement_id: String::new(),
        }
    }
}

#[allow(clippy::result_large_err)]
#[godot_api]
impl Civ192NetBridge {
    /// Connects asynchronously to `ws://` or `wss://` `/ws` endpoint without blocking.
    #[func]
    pub fn connect_universe(
        &mut self,
        ws_url: GString,
        player_handle: GString,
        settlement_id: GString,
    ) -> bool {
        self.disconnect_universe();

        let url_str = ws_url.to_string();
        let handle_str = player_handle.to_string();
        let settlement_str = settlement_id.to_string();

        let handle_opt = (!handle_str.is_empty()).then_some(handle_str);
        let settlement_opt = (!settlement_str.is_empty()).then_some(settlement_str.clone());
        self.default_settlement_id = settlement_str;

        let cfg = SessionConfig::settlement_operator(url_str, handle_opt, settlement_opt);
        match NetworkSession::connect(cfg) {
            Ok(session) => {
                self.session = Some(session);
                self.connection_state = "CONNECTING".to_string();
                self.last_error.clear();
                true
            }
            Err(err) => {
                self.connection_state = "ERROR".to_string();
                self.last_error = err;
                false
            }
        }
    }

    /// Gracefully shuts down the background WebSocket thread and resets local interpolation state.
    #[func]
    pub fn disconnect_universe(&mut self) {
        if let Some(mut session) = self.session.take() {
            session.shutdown();
        }
        self.interpolator.reset();
        self.pending_epoch_events.clear();
        self.pending_command_acks.clear();
        self.latest_settlements.clear();
        self.last_pioneer_greeting = None;
        self.exodus_ships_completed = 0;
        self.exodus_fleet_ignited = false;
        self.epoch_wiped_since_client = false;
        self.connection_state = "DISCONNECTED".to_string();
    }

    /// Returns true while the binary WebSocket link is active.
    #[func]
    pub fn is_connected_to_universe(&self) -> bool {
        self.session
            .as_ref()
            .map(NetworkSession::is_connected)
            .unwrap_or(false)
    }

    /// Drains incoming frames non-blockingly and returns the smoothly interpolated sky Dictionary.
    #[func]
    pub fn poll_interpolated_sky(&mut self, alpha_dt: f64) -> Dictionary {
        self.drain_session_events();

        let mut dict = Dictionary::new();
        dict.set("connected", self.is_connected_to_universe());
        dict.set("connection_state", self.connection_state.as_str());
        dict.set("rtt_ms", self.latest_rtt_ms());
        dict.set("epoch_wiped_since_client", self.epoch_wiped_since_client);

        let dt = if alpha_dt.is_finite() {
            alpha_dt.max(0.0) as f32
        } else {
            0.0
        };

        if let Some(frame) = self.interpolator.sample(dt) {
            populate_sky_dictionary(&mut dict, &frame);
        } else {
            dict.set("has_data", false);
            dict.set("epoch_id", self.current_epoch_id as i64);
            dict.set("civ_number", 0_i64);
            dict.set("civ_label", self.current_civ_label.as_str());
            dict.set("epoch_reset_detected", false);
            dict.set("exodus_ships_completed", self.exodus_ships_completed as i64);
            dict.set("exodus_fleet_ignited", self.exodus_fleet_ignited);
            dict.set("discovered_monolith_count", 0_i64);
            dict.set("unexcavated_monolith_count", 0_i64);
            dict.set("stars", Array::<Dictionary>::new());
        }

        dict
    }

    /// Submits a `DEHYDRATE` command for the specified settlement (`ratio` clamped to `[0.0, 1.0]`).
    /// Returns the assigned monotonic `client_seq`, or `-1` if not connected.
    #[func]
    pub fn cmd_dehydrate(&mut self, settlement_id: GString, ratio: f64) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send DEHYDRATE: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_dehydrate_command(seq, sid, ratio as f32);
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits a `REHYDRATE` command for the specified settlement.
    /// Returns the assigned monotonic `client_seq`, or `-1` if not connected.
    #[func]
    pub fn cmd_rehydrate(&mut self, settlement_id: GString) -> i64 {
        self.cmd_rehydrate_batch(settlement_id, GString::new())
    }

    /// Submits a `REHYDRATE` command targeting an optional dry-vault batch identifier.
    #[func]
    pub fn cmd_rehydrate_batch(
        &mut self,
        settlement_id: GString,
        vault_batch_id: GString,
    ) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let batch_str = vault_batch_id.to_string();
        let batch_opt = (!batch_str.is_empty()).then_some(batch_str);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send REHYDRATE: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_rehydrate_command(seq, sid, batch_opt);
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits an `ENGRAVE_MONOLITH` command to preserve heritage across `Epoch Wipe`.
    #[func]
    pub fn cmd_engrave_monolith(
        &mut self,
        settlement_id: GString,
        stratum_tier: i64,
        title: GString,
        inscription_payload: GString,
        coords_lat_deg: f64,
        coords_lon_deg: f64,
    ) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send ENGRAVE_MONOLITH: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_engrave_monolith_command(
            seq,
            sid,
            stratum_tier.clamp(0, u8::MAX as i64) as u8,
            title.to_string(),
            inscription_payload.to_string(),
            coords_lat_deg as f32,
            coords_lon_deg as f32,
        );
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits a canonical 1-bit Qin-1 human-computer full-adder gate netlist (`carry_in = 0`).
    #[func]
    pub fn cmd_commit_qin1_adder_test(
        &mut self,
        settlement_id: GString,
        a: i64,
        b: i64,
    ) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send COMMIT_CIRCUIT: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let formation_id = format!("qin1-adder-seq-{seq}");
        let frame = build_qin1_full_adder_command(
            seq,
            sid,
            formation_id,
            (a & 1) as u8,
            (b & 1) as u8,
            0,
        );
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits a selectable Qin-1 human-computer gate netlist (`AND`, `OR`, `XOR`, `XNOR`, `NOT`, `HALF_ADDER`, `FULL_ADDER`).
    #[func]
    pub fn cmd_commit_qin1_circuit(
        &mut self,
        settlement_id: GString,
        gate_mode: GString,
        a: i64,
        b: i64,
        cin: i64,
    ) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send COMMIT_CIRCUIT: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let mode_str = gate_mode.to_string();
        let mode_slug = mode_str.trim().to_ascii_lowercase().replace('_', "-");
        let formation_id = if mode_slug.is_empty() {
            format!("qin1-circuit-seq-{seq}")
        } else {
            format!("qin1-{mode_slug}-seq-{seq}")
        };
        let frame = build_qin1_gate_circuit_command(
            seq,
            sid,
            formation_id,
            &mode_str,
            (a & 1) as u8,
            (b & 1) as u8,
            (cin & 1) as u8,
        );
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits a macro physical `MICRO_PERTURBATION` action into the 512-bit integrator.
    #[func]
    pub fn cmd_micro_perturbation(
        &mut self,
        settlement_id: GString,
        kind_code: GString,
        intensity_tier: i64,
    ) -> i64 {
        let kind = match kind_code.to_string().as_str() {
            "IRRIGATION_ALBEDO_SHIFT" => PerturbationKind::IrrigationAlbedoShift,
            "INDUSTRIAL_THERMAL_EXHAUST" => PerturbationKind::IndustrialThermalExhaust,
            "DEEP_NUCLEAR_TEST" => PerturbationKind::DeepNuclearTest,
            "MEGASCALE_MONUMENT_IMPULSE" => PerturbationKind::MegascaleMonumentImpulse,
            other => {
                self.last_error = format!("unknown PerturbationKind: {other}");
                return -1;
            }
        };
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send MICRO_PERTURBATION: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_micro_perturbation_command(
            seq,
            sid,
            kind,
            intensity_tier.clamp(0, u8::MAX as i64) as u8,
        );
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits an `EXCAVATE_MONOLITH` command to recover buried ancestral technology.
    #[func]
    pub fn cmd_excavate_monolith(&mut self, settlement_id: GString, monolith_id: i64) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send EXCAVATE_MONOLITH: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_excavate_monolith_command(seq, sid, monolith_id);
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits an `UPGRADE_VAULT` command to deepen subterranean dry vaults.
    #[func]
    pub fn cmd_upgrade_vault(&mut self, settlement_id: GString) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send UPGRADE_VAULT: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_upgrade_vault_command(seq, sid);
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits a `RUN_EPHEMERIS_FORECAST` command at `8`, `16`, `32`, or `64`-bit precision.
    #[func]
    pub fn cmd_run_ephemeris_forecast(
        &mut self,
        settlement_id: GString,
        precision_bits: i64,
    ) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send RUN_EPHEMERIS_FORECAST: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_run_ephemeris_forecast_command(
            seq,
            sid,
            precision_bits.clamp(8, 64) as u8,
        );
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits a `BUILD_EXODUS_SHIPS` command to add starship hulls to the `30 x 30` array.
    #[func]
    pub fn cmd_build_exodus_ships(&mut self, settlement_id: GString, ship_batch: i64) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send BUILD_EXODUS_SHIPS: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_build_exodus_ships_command(
            seq,
            sid,
            ship_batch.clamp(0, u16::MAX as i64) as u16,
        );
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Submits an `IGNITE_EXODUS_FLEET` command to ignite the 1,000-starship square star array.
    #[func]
    pub fn cmd_ignite_exodus_fleet(&mut self, settlement_id: GString) -> i64 {
        let sid = self.resolve_settlement_id(&settlement_id);
        let Some(session) = self.session.as_ref() else {
            self.last_error = "cannot send IGNITE_EXODUS_FLEET: not connected".to_string();
            return -1;
        };
        let seq = session.allocate_seq();
        let frame = build_ignite_exodus_fleet_command(seq, sid);
        match session.send_frame(frame) {
            Ok(()) => seq as i64,
            Err(e) => {
                self.last_error = e;
                -1
            }
        }
    }

    /// Returns the latest heartbeat RTT estimate in milliseconds, or `-1.0` if unavailable.
    #[func]
    pub fn latest_rtt_ms(&self) -> f64 {
        self.session
            .as_ref()
            .map(NetworkSession::latest_rtt_ms)
            .unwrap_or(-1.0)
    }

    /// Returns the current canonical civilization label (e.g. `"Civ #000"`, `"Civ #192"`).
    #[func]
    pub fn current_civ_label(&self) -> GString {
        GString::from(self.current_civ_label.as_str())
    }

    /// Returns the current authoritative `epoch_id`.
    #[func]
    pub fn current_epoch_id(&self) -> i64 {
        self.current_epoch_id as i64
    }

    /// Returns the most recent network or command error string.
    #[func]
    pub fn last_error(&self) -> GString {
        GString::from(self.last_error.as_str())
    }

    /// Consumes and returns the wake-up chronicle text received in `ServerWelcome`.
    #[func]
    pub fn take_wakeup_chronicle(&mut self) -> GString {
        GString::from(self.last_wakeup_chronicle.take().unwrap_or_default().as_str())
    }

    /// Consumes and returns the pioneer prestige greeting received in `ServerWelcome`.
    #[func]
    pub fn take_pioneer_greeting(&mut self) -> GString {
        GString::from(self.last_pioneer_greeting.take().unwrap_or_default().as_str())
    }

    /// Drains pending `EpochEvent` notices into an Array of Dictionaries.
    #[func]
    pub fn drain_epoch_events(&mut self) -> Array<Dictionary> {
        let mut out = Array::<Dictionary>::new();
        for ev in self.pending_epoch_events.drain(..) {
            let mut d = Dictionary::new();
            d.set("epoch_id", ev.epoch_id as i64);
            d.set("civ_number", ev.civ_number as i64);
            d.set("civ_label", format_civ_label(ev.civ_number).as_str());
            d.set("event_code", ev.event_code.as_str());
            d.set("headline", ev.headline.as_str());
            d.set("detail", ev.detail.as_str());
            d.set("sim_time_years", ev.sim_time_years);
            out.push(&d);
        }
        out
    }

    /// Drains pending `CommandAck` responses into an Array of Dictionaries.
    #[func]
    pub fn drain_command_acks(&mut self) -> Array<Dictionary> {
        let mut out = Array::<Dictionary>::new();
        for ack in self.pending_command_acks.drain(..) {
            let mut d = Dictionary::new();
            d.set("client_seq", ack.client_seq as i64);
            d.set("accepted", ack.accepted);
            d.set("code", ack.code.as_str());
            d.set("message", ack.message.as_str());
            if let Some(summary) = ack.circuit_eval {
                let mut e = Dictionary::new();
                e.set("formation_id", summary.formation_id.as_str());
                e.set("gate_count", summary.gate_count as i64);
                e.set("total_soldiers", summary.total_soldiers as i64);
                e.set("output_unsigned_value", summary.output_unsigned_value as i64);
                e.set("soldier_faults_corrected", summary.soldier_faults_corrected as i64);
                let mut bits = PackedByteArray::new();
                for bit in summary.output_bits {
                    bits.push(bit);
                }
                e.set("output_bits", bits);
                d.set("circuit_eval", e);
            }
            if let Some(forecast) = ack.calendar_forecast {
                d.set("calendar_forecast", calendar_forecast_to_dict(&forecast));
            }
            out.push(&d);
        }
        out
    }

    /// Returns the most recent continental settlements snapshot.
    #[func]
    pub fn get_settlements(&self) -> Array<Dictionary> {
        let mut out = Array::<Dictionary>::new();
        for s in &self.latest_settlements {
            let mut d = Dictionary::new();
            d.set("settlement_id", s.settlement_id.as_str());
            d.set("continent_name", s.continent_name.as_str());
            d.set("civ_number", s.civ_number as i64);
            d.set("civ_label", s.civ_label.as_str());
            d.set("latitude_deg", s.latitude_deg as f64);
            d.set("longitude_deg", s.longitude_deg as f64);
            d.set("awake_population", s.awake_population as i64);
            d.set("dehydrated_rolls", s.dehydrated_rolls as i64);
            d.set("vault_capacity", s.vault_capacity as i64);
            d.set("water_reserves", s.water_reserves as f64);
            d.set("food_reserves", s.food_reserves as f64);
            d.set("vault_fire_risk", s.vault_fire_risk as f64);
            d.set("surface_temp_kelvin", s.surface_temp_kelvin as f64);
            d.set("alive", s.alive);
            d.set("tech_era", tech_era_to_str(s.tech_era));
            d.set("active_sage_persona", s.active_sage_persona.as_str());
            d.set("vault_depth_tier", s.vault_depth_tier as i64);
            d.set("radio_unlocked", s.radio_unlocked);
            out.push(&d);
        }
        out
    }

    fn resolve_settlement_id(&self, provided: &GString) -> String {
        let s = provided.to_string();
        if s.is_empty() {
            self.default_settlement_id.clone()
        } else {
            s
        }
    }

    fn drain_session_events(&mut self) {
        let Some(events) = self.session.as_ref().map(NetworkSession::drain_events) else {
            return;
        };

        for event in events {
            match event {
                SessionEvent::Connected { .. } => {
                    self.connection_state = "CONNECTED".to_string();
                }
                SessionEvent::Disconnected { reason } => {
                    self.connection_state = "RECONNECTING".to_string();
                    self.last_error = reason;
                }
                SessionEvent::RttUpdated { .. } => {}
                SessionEvent::Error { message } => {
                    self.last_error = message;
                }
                SessionEvent::Frame(frame) => self.handle_server_frame(*frame),
            }
        }
    }

    fn handle_server_frame(&mut self, frame: ServerFrame) {
        match frame {
            ServerFrame::ServerWelcome {
                epoch_id,
                current_civ_label,
                epoch_wiped_since_client,
                wakeup_chronicle_log,
                pioneer_greeting,
                exodus_ships_completed,
                exodus_fleet_ignited,
                ..
            } => {
                if epoch_wiped_since_client || epoch_id != self.current_epoch_id {
                    self.interpolator.reset();
                    self.latest_settlements.clear();
                }
                self.current_epoch_id = epoch_id;
                self.current_civ_label = current_civ_label;
                self.epoch_wiped_since_client = epoch_wiped_since_client;
                self.exodus_ships_completed = exodus_ships_completed;
                self.exodus_fleet_ignited = exodus_fleet_ignited;
                if wakeup_chronicle_log.is_some() {
                    self.last_wakeup_chronicle = wakeup_chronicle_log;
                }
                if pioneer_greeting.is_some() {
                    self.last_pioneer_greeting = pioneer_greeting;
                }
            }
            ServerFrame::SkyObservation(snap) => {
                self.current_epoch_id = snap.epoch_id;
                self.current_civ_label = format_civ_label(snap.civ_number);
                self.exodus_ships_completed = snap.exodus_ships_completed;
                self.exodus_fleet_ignited = snap.exodus_fleet_ignited;
                self.interpolator.push_snapshot(snap);
            }
            ServerFrame::SettlementUpdate {
                epoch_id,
                settlements,
            } => {
                self.current_epoch_id = epoch_id;
                self.latest_settlements = settlements;
            }
            ServerFrame::CommandAck {
                client_seq,
                accepted,
                code,
                message,
                circuit_eval,
                calendar_forecast,
            } => {
                self.pending_command_acks.push(PendingCommandAck {
                    client_seq,
                    accepted,
                    code,
                    message,
                    circuit_eval,
                    calendar_forecast,
                });
            }
            ServerFrame::EpochEvent(ev) => {
                self.current_epoch_id = ev.epoch_id;
                self.current_civ_label = format_civ_label(ev.civ_number);
                self.pending_epoch_events.push(ev);
            }
            ServerFrame::HeartbeatAck { .. } => {}
        }
    }
}

fn populate_sky_dictionary(dict: &mut Dictionary, frame: &InterpolatedSkyFrame) {
    dict.set("has_data", true);
    dict.set("epoch_id", frame.epoch_id as i64);
    dict.set("civ_number", frame.civ_number as i64);
    dict.set("civ_label", frame.civ_label.as_str());
    dict.set("epoch_reset_detected", frame.epoch_reset_detected);
    dict.set("server_tick", frame.server_tick as i64);
    dict.set("sim_time_years", frame.sim_time_years);
    dict.set("settlement_id", frame.settlement_id.as_str());
    dict.set("observer_lat_deg", frame.observer_lat_deg as f64);
    dict.set("observer_lon_deg", frame.observer_lon_deg as f64);
    dict.set(
        "surface_radiative_flux_wm2",
        frame.surface_radiative_flux_wm2 as f64,
    );
    dict.set("surface_temp_kelvin", frame.surface_temp_kelvin as f64);
    dict.set(
        "effective_gravity",
        enu_to_godot_vec3(frame.effective_gravity_vec),
    );
    dict.set("era", era_to_str(frame.era));
    dict.set("active_catastrophe", catastrophe_to_str(frame.active_catastrophe));
    dict.set("snow_phase", snow_phase_to_str(frame.snow_phase));
    dict.set("giant_moon_present", frame.giant_moon_present);
    dict.set("giant_moon_azimuth_rad", frame.giant_moon_azimuth_rad as f64);
    dict.set(
        "giant_moon_elevation_rad",
        frame.giant_moon_elevation_rad as f64,
    );
    dict.set("time_compression_factor", frame.time_compression_factor);
    dict.set("exit_portal_active", frame.exit_portal_active);
    dict.set("exodus_ships_completed", frame.exodus_ships_completed as i64);
    dict.set("exodus_fleet_ignited", frame.exodus_fleet_ignited);
    dict.set(
        "discovered_monolith_count",
        frame.discovered_monolith_count as i64,
    );
    dict.set(
        "unexcavated_monolith_count",
        frame.unexcavated_monolith_count as i64,
    );
    if let Some(forecast) = frame.calendar_forecast.as_ref() {
        dict.set("calendar_forecast", calendar_forecast_to_dict(forecast));
    }
    dict.set("snapshot_count", frame.snapshot_count as i64);
    dict.set(
        "extrapolation_age_secs",
        frame.extrapolation_age_secs as f64,
    );

    let mut stars = Array::<Dictionary>::new();
    for s in &frame.stars {
        let mut sd = Dictionary::new();
        sd.set("star_index", s.star_index as i64);
        sd.set("azimuth_rad", s.azimuth_rad as f64);
        sd.set("elevation_rad", s.elevation_rad as f64);
        sd.set("angular_diameter_rad", s.angular_diameter_rad as f64);
        sd.set("apparent_magnitude", s.apparent_magnitude as f64);
        sd.set("polarization_state", polarization_to_str(s.polarization_state));
        sd.set("transverse_angular_vel", s.transverse_angular_vel as f64);
        sd.set("eclipsed", s.eclipsed);
        sd.set("stationary_omen", s.stationary_omen);
        stars.push(&sd);
    }
    dict.set("stars", stars);
}

fn polarization_to_str(p: PolarizationState) -> &'static str {
    match p {
        PolarizationState::SolarCorona => "SOLAR_CORONA",
        PolarizationState::FlyingStar => "FLYING_STAR",
    }
}

fn era_to_str(era: EraClassification) -> &'static str {
    match era {
        EraClassification::StableEra => "STABLE_ERA",
        EraClassification::ChaoticEra => "CHAOTIC_ERA",
    }
}

fn catastrophe_to_str(c: CatastropheKind) -> &'static str {
    match c {
        CatastropheKind::None => "NONE",
        CatastropheKind::EternalNight => "ETERNAL_NIGHT",
        CatastropheKind::GiantSunInferno => "GIANT_SUN_INFERNO",
        CatastropheKind::DualSunZenith => "DUAL_SUN_ZENITH",
        CatastropheKind::TriSolarZenith => "TRI_SOLAR_ZENITH",
        CatastropheKind::TriSolarSyzygy => "TRI_SOLAR_SYZYGY",
        CatastropheKind::GreatRip => "GREAT_RIP",
    }
}

fn snow_phase_to_str(s: AtmosphericSnowPhase) -> &'static str {
    match s {
        AtmosphericSnowPhase::None => "NONE",
        AtmosphericSnowPhase::WaterSnow => "WATER_SNOW",
        AtmosphericSnowPhase::DryIceSnow => "DRY_ICE_SNOW",
        AtmosphericSnowPhase::SolidOxygenNitrogenSnow => "SOLID_OXYGEN_NITROGEN_SNOW",
    }
}

fn tech_era_to_str(era: CivilizationTechEra) -> &'static str {
    match era {
        CivilizationTechEra::BonfireGnomon => "BONFIRE_GNOMON",
        CivilizationTechEra::WarringStatesBronze => "WARRING_STATES_BRONZE",
        CivilizationTechEra::EasternHanCelestialSphere => "EASTERN_HAN_CELESTIAL_SPHERE",
        CivilizationTechEra::SteamRailParallax => "STEAM_RAIL_PARALLAX",
        CivilizationTechEra::RenaissanceGothicSpire => "RENAISSANCE_GOTHIC_SPIRE",
        CivilizationTechEra::QinEmpireHumanComputer => "QIN_EMPIRE_HUMAN_COMPUTER",
        CivilizationTechEra::ModernGlobalNetwork => "MODERN_GLOBAL_NETWORK",
        CivilizationTechEra::AtomicInformationPendulum => "ATOMIC_INFORMATION_PENDULUM",
        CivilizationTechEra::InterstellarExodusShipyard => "INTERSTELLAR_EXODUS_SHIPYARD",
    }
}

fn calendar_forecast_to_dict(forecast: &CalendarForecastSnapshot) -> Dictionary {
    let mut d = Dictionary::new();
    d.set("precision_bits", forecast.precision_bits as i64);
    d.set("horizon_days", forecast.horizon_days as f64);
    d.set("predicted_era", era_to_str(forecast.predicted_era));
    let mut curve = PackedFloat32Array::new();
    for temp in &forecast.predicted_temp_kelvin_curve {
        curve.push(*temp);
    }
    d.set("predicted_temp_kelvin_curve", curve);
    d.set("eclipse_blind_spot_risk", forecast.eclipse_blind_spot_risk);
    d.set(
        "chaos_divergence_index",
        forecast.chaos_divergence_index as f64,
    );
    d.set(
        "generated_sim_time_years",
        forecast.generated_sim_time_years,
    );
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enu_to_godot_maps_gravity_axes_accurately() {
        assert_eq!(enu_to_godot_xyz([0.0, 0.0, -9.81]), [0.0, -9.81, 0.0]);
        assert_eq!(enu_to_godot_xyz([0.0, 0.0, 1.8]), [0.0, 1.8, 0.0]);
        assert_eq!(enu_to_godot_xyz([1.2, 3.4, 2.5]), [1.2, 2.5, -3.4]);
    }
}
