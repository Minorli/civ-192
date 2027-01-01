//! Non-blocking binary WebSocket background session for `civ192-gdext`.
//!
//! Runs a dedicated single-threaded Tokio runtime with `rustls` TLS support
//! (compatible with both plain `ws://` and Lucky HTTPS/WSS `wss://` reverse
//! proxies). Exposes lock-free / wait-free queues so Godot's 60-144 FPS render
//! thread never blocks on network I/O.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Once};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossbeam_channel::{Receiver, Sender, unbounded};
use futures_util::{SinkExt, StreamExt};
use protocol_wire::{
    ClientFrame, ClientRole, CommandPayload, HEARTBEAT_INTERVAL_SECS, LogicGateKind, LogicGateSpec,
    PROTOCOL_VERSION_V1, PerturbationKind, ServerFrame, SignalRef, decode_server_frame,
    encode_client_frame,
};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

static TLS_PROVIDER_INIT: Once = Once::new();

fn ensure_rustls_provider() {
    TLS_PROVIDER_INIT.call_once(|| {
        // Use the `ring` crypto backend so cross-platform Godot exports avoid
        // cmake/nasm toolchain requirements of `aws-lc-rs`.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

/// Returns the current Unix epoch time in milliseconds.
pub fn unix_timestamp_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Formats a deterministic idempotency key for an uplink command.
pub fn next_idempotency_key(prefix: &str, client_seq: u64, now_ms: u64) -> String {
    format!("{prefix}-{client_seq}-{now_ms}")
}

/// Configuration for a background `NetworkSession`.
#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub ws_url: String,
    pub role: ClientRole,
    pub player_handle: Option<String>,
    pub settlement_id: Option<String>,
    pub last_known_epoch_id: Option<u64>,
    pub heartbeat_interval_secs: u64,
    pub reconnect_backoff_min_ms: u64,
    pub reconnect_backoff_max_ms: u64,
}

impl SessionConfig {
    pub fn settlement_operator(
        ws_url: impl Into<String>,
        player_handle: Option<String>,
        settlement_id: Option<String>,
    ) -> Self {
        Self {
            ws_url: ws_url.into(),
            role: ClientRole::SettlementOperator,
            player_handle,
            settlement_id,
            last_known_epoch_id: None,
            heartbeat_interval_secs: HEARTBEAT_INTERVAL_SECS as u64,
            reconnect_backoff_min_ms: 500,
            reconnect_backoff_max_ms: 8_000,
        }
    }
}

/// Builds the canonical `ClientHello` handshake frame.
pub fn build_client_hello(cfg: &SessionConfig, last_known_epoch_id: Option<u64>) -> ClientFrame {
    ClientFrame::ClientHello {
        protocol_version: PROTOCOL_VERSION_V1,
        role: cfg.role,
        player_handle: cfg.player_handle.clone(),
        settlement_id: cfg.settlement_id.clone(),
        last_known_epoch_id,
    }
}

/// Builds a keepalive `Heartbeat` frame (every 15 seconds by default).
pub fn build_heartbeat(client_timestamp_ms: u64, echo_nonce: u64) -> ClientFrame {
    ClientFrame::Heartbeat {
        client_timestamp_ms,
        echo_nonce,
    }
}

/// Builds a `DEHYDRATE` command frame with ratio clamped to `[0.0, 1.0]`.
pub fn build_dehydrate_command(
    client_seq: u64,
    settlement_id: String,
    population_ratio: f32,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("dehydrate", client_seq, now_ms),
        payload: CommandPayload::Dehydrate {
            settlement_id,
            population_ratio: population_ratio.clamp(0.0, 1.0),
        },
    }
}

/// Builds a `REHYDRATE` command frame.
pub fn build_rehydrate_command(
    client_seq: u64,
    settlement_id: String,
    vault_batch_id: Option<String>,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("rehydrate", client_seq, now_ms),
        payload: CommandPayload::Rehydrate {
            settlement_id,
            vault_batch_id,
        },
    }
}

/// Builds an `ENGRAVE_MONOLITH` command frame for cross-epoch stone inscriptions.
pub fn build_engrave_monolith_command(
    client_seq: u64,
    settlement_id: String,
    stratum_tier: u8,
    title: String,
    inscription_payload: String,
    coords_lat_deg: f32,
    coords_lon_deg: f32,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("monolith", client_seq, now_ms),
        payload: CommandPayload::EngraveMonolith {
            settlement_id,
            stratum_tier,
            title,
            inscription_payload,
            coords_lat_deg,
            coords_lon_deg,
        },
    }
}

/// Builds a `MICRO_PERTURBATION` command frame.
pub fn build_micro_perturbation_command(
    client_seq: u64,
    settlement_id: String,
    kind: PerturbationKind,
    intensity_tier: u8,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("perturb", client_seq, now_ms),
        payload: CommandPayload::MicroPerturbation {
            settlement_id,
            kind,
            intensity_tier,
        },
    }
}

/// Builds an `EXCAVATE_MONOLITH` command frame for deep-crust archaeological excavation.
pub fn build_excavate_monolith_command(
    client_seq: u64,
    settlement_id: String,
    monolith_id: i64,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("excavate", client_seq, now_ms),
        payload: CommandPayload::ExcavateMonolith {
            settlement_id,
            monolith_id,
        },
    }
}

/// Builds an `UPGRADE_VAULT` command frame to deepen subterranean dry-vault survival tiers.
pub fn build_upgrade_vault_command(client_seq: u64, settlement_id: String) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("upgrade-vault", client_seq, now_ms),
        payload: CommandPayload::UpgradeVault { settlement_id },
    }
}

/// Builds a `RUN_EPHEMERIS_FORECAST` command frame using finite-precision (`8/16/32/64`-bit) arithmetic.
pub fn build_run_ephemeris_forecast_command(
    client_seq: u64,
    settlement_id: String,
    precision_bits: u8,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    let canonical_bits = match precision_bits {
        8 | 16 | 32 | 64 => precision_bits,
        b if b < 12 => 8,
        b if b < 24 => 16,
        b if b < 48 => 32,
        _ => 64,
    };
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("ephemeris", client_seq, now_ms),
        payload: CommandPayload::RunEphemerisForecast {
            settlement_id,
            precision_bits: canonical_bits,
        },
    }
}

/// Builds a `BUILD_EXODUS_SHIPS` command frame to construct hulls in the `30 x 30` star array.
pub fn build_build_exodus_ships_command(
    client_seq: u64,
    settlement_id: String,
    ship_batch: u16,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("exodus-build", client_seq, now_ms),
        payload: CommandPayload::BuildExodusShips {
            settlement_id,
            ship_batch,
        },
    }
}

/// Builds an `IGNITE_EXODUS_FLEET` command frame to ignite all 1,000 synchronous-orbit starships.
pub fn build_ignite_exodus_fleet_command(client_seq: u64, settlement_id: String) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("exodus-ignite", client_seq, now_ms),
        payload: CommandPayload::IgniteExodusFleet { settlement_id },
    }
}

/// Builds a canonical Qin-1 1-bit full-adder gate netlist (`a`, `b`, `carry_in` -> `[sum, carry_out]`).
///
/// Gate topology (5 gates, 15 flag-bearing soldiers):
/// - Gate 0 (`XOR`): `a ^ b`
/// - Gate 1 (`XOR`, output): `(a ^ b) ^ carry_in`  -> `sum`
/// - Gate 2 (`AND`): `a & b`
/// - Gate 3 (`AND`): `(a ^ b) & carry_in`
/// - Gate 4 (`OR`, output):  `(a & b) | ((a ^ b) & carry_in)` -> `carry_out`
pub fn build_qin1_full_adder_command(
    client_seq: u64,
    settlement_id: String,
    formation_id: String,
    a: u8,
    b: u8,
    carry_in: u8,
) -> ClientFrame {
    let now_ms = unix_timestamp_ms();
    let gates = vec![
        LogicGateSpec {
            gate_id: 0,
            kind: LogicGateKind::Xor,
            inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
            is_output: false,
        },
        LogicGateSpec {
            gate_id: 1,
            kind: LogicGateKind::Xor,
            inputs: vec![SignalRef::GateOutput(0), SignalRef::PrimaryInput(2)],
            is_output: true,
        },
        LogicGateSpec {
            gate_id: 2,
            kind: LogicGateKind::And,
            inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
            is_output: false,
        },
        LogicGateSpec {
            gate_id: 3,
            kind: LogicGateKind::And,
            inputs: vec![SignalRef::GateOutput(0), SignalRef::PrimaryInput(2)],
            is_output: false,
        },
        LogicGateSpec {
            gate_id: 4,
            kind: LogicGateKind::Or,
            inputs: vec![SignalRef::GateOutput(2), SignalRef::GateOutput(3)],
            is_output: true,
        },
    ];

    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key("qin1-adder", client_seq, now_ms),
        payload: CommandPayload::CommitCircuit {
            settlement_id,
            formation_id,
            register_width: 1,
            primary_inputs: vec![a & 1, b & 1, carry_in & 1],
            gates,
            eval_cycles: 1,
        },
    }
}

/// Builds a Qin-1 human-formation logic gate circuit for the requested gate mode.
///
/// Supported modes (case-insensitive):
/// - `"AND"` (`1` `And` gate on inputs `0, 1`; `3` soldiers)
/// - `"OR"` (`1` `Or` gate on inputs `0, 1`; `3` soldiers)
/// - `"XOR"` (`1` `Xor` gate on inputs `0, 1`; `3` soldiers)
/// - `"XNOR"` (`1` `Xnor` gate on inputs `0, 1`; `3` soldiers)
/// - `"NOT"` (`1` `Not` gate on input `0`; `2` soldiers)
/// - `"HALF_ADDER"` (`Xor` sum output + `And` carry output on inputs `0, 1`; `6` soldiers)
/// - `"FULL_ADDER"` (default: delegates to the canonical 5-gate full-adder topology; `15` soldiers)
pub fn build_qin1_gate_circuit_command(
    client_seq: u64,
    settlement_id: String,
    formation_id: String,
    gate_mode: &str,
    a: u8,
    b: u8,
    carry_in: u8,
) -> ClientFrame {
    let normalized = gate_mode.trim().to_ascii_uppercase();
    let now_ms = unix_timestamp_ms();
    let (mode_slug, primary_inputs, gates) = match normalized.as_str() {
        "AND" => (
            "and",
            vec![a & 1, b & 1],
            vec![LogicGateSpec {
                gate_id: 0,
                kind: LogicGateKind::And,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                is_output: true,
            }],
        ),
        "OR" => (
            "or",
            vec![a & 1, b & 1],
            vec![LogicGateSpec {
                gate_id: 0,
                kind: LogicGateKind::Or,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                is_output: true,
            }],
        ),
        "XOR" => (
            "xor",
            vec![a & 1, b & 1],
            vec![LogicGateSpec {
                gate_id: 0,
                kind: LogicGateKind::Xor,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                is_output: true,
            }],
        ),
        "XNOR" => (
            "xnor",
            vec![a & 1, b & 1],
            vec![LogicGateSpec {
                gate_id: 0,
                kind: LogicGateKind::Xnor,
                inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                is_output: true,
            }],
        ),
        "NOT" => (
            "not",
            vec![a & 1],
            vec![LogicGateSpec {
                gate_id: 0,
                kind: LogicGateKind::Not,
                inputs: vec![SignalRef::PrimaryInput(0)],
                is_output: true,
            }],
        ),
        "HALF_ADDER" => (
            "half-adder",
            vec![a & 1, b & 1],
            vec![
                LogicGateSpec {
                    gate_id: 0,
                    kind: LogicGateKind::Xor,
                    inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                    is_output: true,
                },
                LogicGateSpec {
                    gate_id: 1,
                    kind: LogicGateKind::And,
                    inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
                    is_output: true,
                },
            ],
        ),
        _ => {
            return build_qin1_full_adder_command(
                client_seq,
                settlement_id,
                formation_id,
                a,
                b,
                carry_in,
            );
        }
    };

    ClientFrame::ClientCommand {
        client_seq,
        idempotency_key: next_idempotency_key(&format!("qin1-{mode_slug}"), client_seq, now_ms),
        payload: CommandPayload::CommitCircuit {
            settlement_id,
            formation_id,
            register_width: 1,
            primary_inputs,
            gates,
            eval_cycles: 1,
        },
    }
}

/// Validates a WebSocket URL and ensures it uses `ws://` or `wss://`.
pub fn validate_ws_url(ws_url: &str) -> Result<url::Url, String> {
    let parsed = url::Url::parse(ws_url).map_err(|e| format!("invalid WebSocket URL: {e}"))?;
    match parsed.scheme() {
        "ws" | "wss" => Ok(parsed),
        other => Err(format!(
            "unsupported WebSocket scheme '{other}' (expected 'ws' or 'wss')"
        )),
    }
}

/// Events emitted by the background WebSocket thread toward Godot's render thread.
#[derive(Debug, Clone)]
pub enum SessionEvent {
    Connected { url: String },
    Disconnected { reason: String },
    Frame(Box<ServerFrame>),
    RttUpdated { rtt_ms: f64 },
    Error { message: String },
}

enum WorkerCommand {
    SendFrame(ClientFrame),
    Shutdown,
}

struct SharedState {
    connected: AtomicBool,
    latest_rtt_bits: AtomicU64,
    has_epoch: AtomicBool,
    last_epoch_id: AtomicU64,
}

impl SharedState {
    fn new(initial_epoch_id: Option<u64>) -> Self {
        Self {
            connected: AtomicBool::new(false),
            latest_rtt_bits: AtomicU64::new((-1.0_f64).to_bits()),
            has_epoch: AtomicBool::new(initial_epoch_id.is_some()),
            last_epoch_id: AtomicU64::new(initial_epoch_id.unwrap_or(0)),
        }
    }

    fn set_epoch(&self, epoch_id: u64) {
        self.last_epoch_id.store(epoch_id, Ordering::Release);
        self.has_epoch.store(true, Ordering::Release);
    }

    fn get_epoch(&self) -> Option<u64> {
        if self.has_epoch.load(Ordering::Acquire) {
            Some(self.last_epoch_id.load(Ordering::Acquire))
        } else {
            None
        }
    }

    fn set_rtt_ms(&self, rtt_ms: f64) {
        self.latest_rtt_bits
            .store(rtt_ms.max(0.0).to_bits(), Ordering::Release);
    }

    fn get_rtt_ms(&self) -> f64 {
        f64::from_bits(self.latest_rtt_bits.load(Ordering::Acquire))
    }
}

/// Handle to the running non-blocking binary WebSocket background worker.
pub struct NetworkSession {
    outgoing_tx: UnboundedSender<WorkerCommand>,
    incoming_rx: Receiver<SessionEvent>,
    shared: Arc<SharedState>,
    next_seq: AtomicU64,
    worker: Option<JoinHandle<()>>,
}

impl NetworkSession {
    /// Spawns the background Tokio WebSocket worker thread without blocking.
    pub fn connect(config: SessionConfig) -> Result<Self, String> {
        validate_ws_url(&config.ws_url)?;
        ensure_rustls_provider();

        let (outgoing_tx, outgoing_rx) = unbounded_channel();
        let (incoming_tx, incoming_rx) = unbounded();
        let shared = Arc::new(SharedState::new(config.last_known_epoch_id));
        let worker_shared = Arc::clone(&shared);

        let worker = thread::Builder::new()
            .name("civ192-net".to_string())
            .spawn(move || {
                let runtime = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        let _ = incoming_tx.send(SessionEvent::Error {
                            message: format!("failed to start Tokio network runtime: {e}"),
                        });
                        return;
                    }
                };
                runtime.block_on(run_worker(config, outgoing_rx, incoming_tx, worker_shared));
            })
            .map_err(|e| format!("failed to spawn civ192-net thread: {e}"))?;

        Ok(Self {
            outgoing_tx,
            incoming_rx,
            shared,
            next_seq: AtomicU64::new(1),
            worker: Some(worker),
        })
    }

    /// Allocates the next monotonic `client_seq`.
    pub fn allocate_seq(&self) -> u64 {
        self.next_seq.fetch_add(1, Ordering::Relaxed)
    }

    /// Queues an outbound `ClientFrame` without blocking the render thread.
    pub fn send_frame(&self, frame: ClientFrame) -> Result<(), String> {
        self.outgoing_tx
            .send(WorkerCommand::SendFrame(frame))
            .map_err(|_| "network worker channel is closed".to_string())
    }

    /// Non-blocking pop of all queued inbound events.
    pub fn drain_events(&self) -> Vec<SessionEvent> {
        let mut events = Vec::new();
        while let Ok(ev) = self.incoming_rx.try_recv() {
            events.push(ev);
        }
        events
    }

    /// Returns true while the WebSocket session is actively connected.
    pub fn is_connected(&self) -> bool {
        self.shared.connected.load(Ordering::Acquire)
    }

    /// Returns the most recent RTT estimate in milliseconds, or `-1.0` if unavailable.
    pub fn latest_rtt_ms(&self) -> f64 {
        self.shared.get_rtt_ms()
    }

    /// Signals the background worker to close the WebSocket and joins the thread.
    pub fn shutdown(&mut self) {
        let _ = self.outgoing_tx.send(WorkerCommand::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
        self.shared.connected.store(false, Ordering::Release);
    }
}

impl Drop for NetworkSession {
    fn drop(&mut self) {
        self.shutdown();
    }
}

const MAX_PENDING_HEARTBEATS: usize = 64;

async fn run_worker(
    config: SessionConfig,
    mut outgoing_rx: tokio::sync::mpsc::UnboundedReceiver<WorkerCommand>,
    incoming_tx: Sender<SessionEvent>,
    shared: Arc<SharedState>,
) {
    let mut backoff_ms = config.reconnect_backoff_min_ms.max(100);
    let max_backoff_ms = config.reconnect_backoff_max_ms.max(backoff_ms);
    let mut echo_nonce: u64 = 1;

    loop {
        let connect_result = connect_async(&config.ws_url).await;
        let (ws_stream, _response) = match connect_result {
            Ok(pair) => {
                backoff_ms = config.reconnect_backoff_min_ms.max(100);
                pair
            }
            Err(e) => {
                shared.connected.store(false, Ordering::Release);
                let _ = incoming_tx.send(SessionEvent::Error {
                    message: format!("connect failed ({}): {e}", config.ws_url),
                });
                let shutdown = sleep_or_shutdown(&mut outgoing_rx, backoff_ms).await;
                if shutdown {
                    break;
                }
                backoff_ms = (backoff_ms.saturating_mul(2)).min(max_backoff_ms);
                continue;
            }
        };

        shared.connected.store(true, Ordering::Release);
        let _ = incoming_tx.send(SessionEvent::Connected {
            url: config.ws_url.clone(),
        });

        let (mut write, mut read) = ws_stream.split();

        let hello = build_client_hello(&config, shared.get_epoch());
        if let Err(e) = send_binary_frame(&mut write, &hello).await {
            shared.connected.store(false, Ordering::Release);
            let _ = incoming_tx.send(SessionEvent::Disconnected {
                reason: format!("ClientHello failed: {e}"),
            });
            if sleep_or_shutdown(&mut outgoing_rx, backoff_ms).await {
                break;
            }
            backoff_ms = (backoff_ms.saturating_mul(2)).min(max_backoff_ms);
            continue;
        }

        let mut hb_secs = config.heartbeat_interval_secs.max(1);
        let mut hb_interval = tokio::time::interval(Duration::from_secs(hb_secs));
        hb_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // Consume immediate first tick so first heartbeat fires after `hb_secs`.
        hb_interval.tick().await;

        let mut pending_heartbeats: HashMap<u64, Instant> = HashMap::new();
        let mut should_exit = false;
        let disconnect_reason: String;

        loop {
            tokio::select! {
                _ = hb_interval.tick() => {
                    let nonce = echo_nonce;
                    echo_nonce = echo_nonce.wrapping_add(1);
                    if pending_heartbeats.len() >= MAX_PENDING_HEARTBEATS {
                        if let Some(&oldest_key) = pending_heartbeats.keys().min() {
                            pending_heartbeats.remove(&oldest_key);
                        }
                    }
                    pending_heartbeats.insert(nonce, Instant::now());
                    let hb = build_heartbeat(unix_timestamp_ms(), nonce);
                    if let Err(e) = send_binary_frame(&mut write, &hb).await {
                        disconnect_reason = format!("heartbeat write failed: {e}");
                        break;
                    }
                }
                cmd = outgoing_rx.recv() => {
                    match cmd {
                        Some(WorkerCommand::SendFrame(frame)) => {
                            if let Err(e) = send_binary_frame(&mut write, &frame).await {
                                disconnect_reason = format!("command write failed: {e}");
                                break;
                            }
                        }
                        Some(WorkerCommand::Shutdown) | None => {
                            let _ = write.send(Message::Close(None)).await;
                            should_exit = true;
                            disconnect_reason = "client requested disconnect".to_string();
                            break;
                        }
                    }
                }
                incoming = read.next() => {
                    match incoming {
                        Some(Ok(Message::Binary(bytes))) => {
                            match decode_server_frame(&bytes) {
                                Ok(frame) => {
                                    match &frame {
                                        ServerFrame::HeartbeatAck { client_timestamp_ms, echo_nonce: ack_nonce, .. } => {
                                            let rtt_ms = if let Some(sent_at) = pending_heartbeats.remove(ack_nonce) {
                                                sent_at.elapsed().as_secs_f64() * 1000.0
                                            } else {
                                                unix_timestamp_ms().saturating_sub(*client_timestamp_ms) as f64
                                            };
                                            shared.set_rtt_ms(rtt_ms);
                                            let _ = incoming_tx.send(SessionEvent::RttUpdated { rtt_ms });
                                        }
                                        ServerFrame::ServerWelcome { epoch_id, heartbeat_interval_secs, .. } => {
                                            shared.set_epoch(*epoch_id);
                                            let requested = (*heartbeat_interval_secs).max(1) as u64;
                                            if requested != hb_secs {
                                                hb_secs = requested;
                                                hb_interval = tokio::time::interval(Duration::from_secs(hb_secs));
                                                hb_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                                                hb_interval.tick().await;
                                            }
                                        }
                                        ServerFrame::SkyObservation(snap) => {
                                            shared.set_epoch(snap.epoch_id);
                                        }
                                        ServerFrame::SettlementUpdate { epoch_id, .. } => {
                                            shared.set_epoch(*epoch_id);
                                        }
                                        ServerFrame::EpochEvent(ev) => {
                                            shared.set_epoch(ev.epoch_id);
                                        }
                                        ServerFrame::CommandAck { .. } => {}
                                    }
                                    let _ = incoming_tx.send(SessionEvent::Frame(Box::new(frame)));
                                }
                                Err(e) => {
                                    let _ = incoming_tx.send(SessionEvent::Error {
                                        message: format!("binary MessagePack decode error: {e}"),
                                    });
                                }
                            }
                        }
                        Some(Ok(Message::Ping(payload))) => {
                            if let Err(e) = write.send(Message::Pong(payload)).await {
                                disconnect_reason = format!("pong write failed: {e}");
                                break;
                            }
                        }
                        Some(Ok(Message::Text(_))) => {
                            let _ = incoming_tx.send(SessionEvent::Error {
                                message: "ignored unexpected WebSocket text frame (binary MessagePack required)".to_string(),
                            });
                        }
                        Some(Ok(Message::Pong(_))) | Some(Ok(Message::Frame(_))) => {}
                        Some(Ok(Message::Close(frame))) => {
                            disconnect_reason = format!("server closed WebSocket: {frame:?}");
                            break;
                        }
                        Some(Err(e)) => {
                            disconnect_reason = format!("WebSocket read error: {e}");
                            break;
                        }
                        None => {
                            disconnect_reason = "WebSocket stream ended".to_string();
                            break;
                        }
                    }
                }
            }
        }

        shared.connected.store(false, Ordering::Release);
        let _ = incoming_tx.send(SessionEvent::Disconnected {
            reason: disconnect_reason,
        });

        if should_exit {
            break;
        }
        if sleep_or_shutdown(&mut outgoing_rx, backoff_ms).await {
            break;
        }
        backoff_ms = (backoff_ms.saturating_mul(2)).min(max_backoff_ms);
    }
}

async fn send_binary_frame<S>(write: &mut S, frame: &ClientFrame) -> Result<(), String>
where
    S: futures_util::Sink<Message> + Unpin,
    S::Error: std::fmt::Display,
{
    let payload = encode_client_frame(frame).map_err(|e| e.to_string())?;
    write
        .send(Message::Binary(payload))
        .await
        .map_err(|e| e.to_string())
}

async fn sleep_or_shutdown(
    outgoing_rx: &mut tokio::sync::mpsc::UnboundedReceiver<WorkerCommand>,
    delay_ms: u64,
) -> bool {
    let sleep = tokio::time::sleep(Duration::from_millis(delay_ms));
    tokio::pin!(sleep);
    loop {
        tokio::select! {
            _ = &mut sleep => return false,
            cmd = outgoing_rx.recv() => {
                match cmd {
                    Some(WorkerCommand::Shutdown) | None => return true,
                    Some(WorkerCommand::SendFrame(_)) => {
                        // Drop queued commands while disconnected; reconnect will re-sync epoch.
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol_wire::decode_client_frame;

    #[test]
    fn client_hello_roundtrip_matches_protocol_wire() {
        let cfg = SessionConfig::settlement_operator(
            "wss://example.com:16666/ws",
            Some("wangmiao".to_string()),
            Some("east-basin".to_string()),
        );
        let frame = build_client_hello(&cfg, Some(7));
        let bytes = encode_client_frame(&frame).expect("encode ClientHello");
        let decoded = decode_client_frame(&bytes).expect("decode ClientHello");
        assert_eq!(frame, decoded);
        match decoded {
            ClientFrame::ClientHello {
                protocol_version,
                role,
                player_handle,
                settlement_id,
                last_known_epoch_id,
            } => {
                assert_eq!(protocol_version, PROTOCOL_VERSION_V1);
                assert_eq!(role, ClientRole::SettlementOperator);
                assert_eq!(player_handle.as_deref(), Some("wangmiao"));
                assert_eq!(settlement_id.as_deref(), Some("east-basin"));
                assert_eq!(last_known_epoch_id, Some(7));
            }
            other => panic!("unexpected frame variant: {other:?}"),
        }
    }

    #[test]
    fn heartbeat_roundtrip_matches_protocol_wire() {
        let frame = build_heartbeat(1_735_600_000_123, 42);
        let bytes = encode_client_frame(&frame).expect("encode Heartbeat");
        let decoded = decode_client_frame(&bytes).expect("decode Heartbeat");
        assert_eq!(frame, decoded);
        match decoded {
            ClientFrame::Heartbeat {
                client_timestamp_ms,
                echo_nonce,
            } => {
                assert_eq!(client_timestamp_ms, 1_735_600_000_123);
                assert_eq!(echo_nonce, 42);
            }
            other => panic!("unexpected frame variant: {other:?}"),
        }
        assert_eq!(HEARTBEAT_INTERVAL_SECS, 15);
    }

    #[test]
    fn dehydrate_command_roundtrip_and_clamps_ratio() {
        let frame = build_dehydrate_command(9, "west-plateau".to_string(), 1.4);
        let bytes = encode_client_frame(&frame).expect("encode Dehydrate");
        let decoded = decode_client_frame(&bytes).expect("decode Dehydrate");
        assert_eq!(frame, decoded);
        match decoded {
            ClientFrame::ClientCommand {
                client_seq,
                idempotency_key,
                payload:
                    CommandPayload::Dehydrate {
                        settlement_id,
                        population_ratio,
                    },
            } => {
                assert_eq!(client_seq, 9);
                assert!(idempotency_key.starts_with("dehydrate-9-"));
                assert_eq!(settlement_id, "west-plateau");
                assert!((population_ratio - 1.0).abs() < 1e-6);
            }
            other => panic!("unexpected frame variant: {other:?}"),
        }
    }

    #[test]
    fn qin1_full_adder_netlist_truth_table_and_soldier_count() {
        for a in 0..=1u8 {
            for b in 0..=1u8 {
                for cin in 0..=1u8 {
                    let frame = build_qin1_full_adder_command(
                        10,
                        "east-basin".to_string(),
                        "qin1-test".to_string(),
                        a,
                        b,
                        cin,
                    );
                    let bytes = encode_client_frame(&frame).expect("encode CommitCircuit");
                    let decoded = decode_client_frame(&bytes).expect("decode CommitCircuit");
                    assert_eq!(frame, decoded);

                    let CommandPayload::CommitCircuit {
                        primary_inputs,
                        gates,
                        ..
                    } = (match decoded {
                        ClientFrame::ClientCommand { payload, .. } => payload,
                        _ => panic!("expected ClientCommand"),
                    })
                    else {
                        panic!("expected CommitCircuit");
                    };

                    let total_soldiers: u32 = gates.iter().map(|g| g.kind.soldier_count()).sum();
                    assert_eq!(total_soldiers, 15);

                    let mut gate_vals = [0u8; 5];
                    for gate in &gates {
                        let read_sig = |s: SignalRef| -> u8 {
                            match s {
                                SignalRef::PrimaryInput(i) => primary_inputs[i as usize] & 1,
                                SignalRef::GateOutput(id) => gate_vals[id as usize] & 1,
                                SignalRef::ConstBit(v) => v & 1,
                            }
                        };
                        let x = read_sig(gate.inputs[0]);
                        let y = read_sig(gate.inputs[1]);
                        gate_vals[gate.gate_id as usize] = match gate.kind {
                            LogicGateKind::Xor => x ^ y,
                            LogicGateKind::And => x & y,
                            LogicGateKind::Or => x | y,
                            other => panic!("unexpected gate {other:?}"),
                        };
                    }

                    let sum = gate_vals[1];
                    let cout = gate_vals[4];
                    assert_eq!((cout << 1) | sum, a + b + cin);
                }
            }
        }
    }

    #[test]
    fn validate_ws_url_accepts_ws_and_wss_only() {
        assert!(validate_ws_url("ws://127.0.0.1:9192/ws").is_ok());
        assert!(validate_ws_url("wss://civ192.example.com:16666/ws").is_ok());
        assert!(validate_ws_url("https://civ192.example.com:16666/ws").is_err());
        assert!(validate_ws_url("not a url").is_err());
    }

    #[test]
    fn v020_phase3_and_phase4_commands_roundtrip() {
        let frames = [
            build_excavate_monolith_command(11, "east-basin".to_string(), 7),
            build_upgrade_vault_command(12, "east-basin".to_string()),
            build_run_ephemeris_forecast_command(13, "east-basin".to_string(), 16),
            build_run_ephemeris_forecast_command(14, "east-basin".to_string(), 64),
            build_build_exodus_ships_command(15, "east-basin".to_string(), 100),
            build_ignite_exodus_fleet_command(16, "east-basin".to_string()),
        ];

        for frame in frames {
            let bytes = encode_client_frame(&frame).expect("encode v0.2.0 command");
            let decoded = decode_client_frame(&bytes).expect("decode v0.2.0 command");
            assert_eq!(frame, decoded);
        }
    }

    #[test]
    fn qin1_gate_circuit_command_covers_all_modes_and_truth_tables() {
        fn eval_circuit(primary_inputs: &[u8], gates: &[LogicGateSpec]) -> Vec<u8> {
            let mut vals = vec![0u8; gates.len()];
            let mut outputs = Vec::new();
            for gate in gates {
                let read = |s: SignalRef, vals: &[u8]| -> u8 {
                    match s {
                        SignalRef::PrimaryInput(i) => primary_inputs[i as usize] & 1,
                        SignalRef::GateOutput(id) => vals[id as usize] & 1,
                        SignalRef::ConstBit(v) => v & 1,
                    }
                };
                let out = match gate.kind {
                    LogicGateKind::Not => 1 - read(gate.inputs[0], &vals),
                    LogicGateKind::And => {
                        read(gate.inputs[0], &vals) & read(gate.inputs[1], &vals)
                    }
                    LogicGateKind::Or => {
                        read(gate.inputs[0], &vals) | read(gate.inputs[1], &vals)
                    }
                    LogicGateKind::Xor => {
                        read(gate.inputs[0], &vals) ^ read(gate.inputs[1], &vals)
                    }
                    LogicGateKind::Xnor => {
                        1 - (read(gate.inputs[0], &vals) ^ read(gate.inputs[1], &vals))
                    }
                    other => panic!("unexpected gate kind {other:?}"),
                };
                vals[gate.gate_id as usize] = out;
                if gate.is_output {
                    outputs.push(out);
                }
            }
            outputs
        }

        let modes = [
            ("AND", 1usize, 3u32),
            ("or", 1, 3),
            ("Xor", 1, 3),
            ("xnor", 1, 3),
            ("NOT", 1, 2),
            ("half_adder", 2, 6),
            ("FULL_ADDER", 5, 15),
            ("unknown_default", 5, 15),
        ];

        for (mode, expected_gates, expected_soldiers) in modes {
            for a in 0..=1u8 {
                for b in 0..=1u8 {
                    for cin in 0..=1u8 {
                        let frame = build_qin1_gate_circuit_command(
                            20,
                            "east-basin".to_string(),
                            format!("qin1-{mode}"),
                            mode,
                            a,
                            b,
                            cin,
                        );
                        let bytes = encode_client_frame(&frame).expect("encode gate circuit");
                        let decoded = decode_client_frame(&bytes).expect("decode gate circuit");
                        assert_eq!(frame, decoded);

                        let ClientFrame::ClientCommand {
                            payload:
                                CommandPayload::CommitCircuit {
                                    primary_inputs,
                                    gates,
                                    ..
                                },
                            ..
                        } = decoded
                        else {
                            panic!("expected CommitCircuit");
                        };

                        assert_eq!(gates.len(), expected_gates, "gate count for {mode}");
                        let soldiers: u32 = gates.iter().map(|g| g.kind.soldier_count()).sum();
                        assert_eq!(soldiers, expected_soldiers, "soldier count for {mode}");

                        let outs = eval_circuit(&primary_inputs, &gates);
                        match mode.to_ascii_uppercase().as_str() {
                            "AND" => assert_eq!(outs, vec![a & b]),
                            "OR" => assert_eq!(outs, vec![a | b]),
                            "XOR" => assert_eq!(outs, vec![a ^ b]),
                            "XNOR" => assert_eq!(outs, vec![1 - (a ^ b)]),
                            "NOT" => assert_eq!(outs, vec![1 - a]),
                            "HALF_ADDER" => assert_eq!(outs, vec![a ^ b, a & b]),
                            _ => {
                                let sum = (a + b + cin) & 1;
                                let cout = ((a + b + cin) >> 1) & 1;
                                assert_eq!(outs, vec![sum, cout]);
                            }
                        }
                    }
                }
            }
        }
    }
}
