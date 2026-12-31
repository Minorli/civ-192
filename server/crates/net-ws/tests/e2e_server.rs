//! Comprehensive end-to-end integration tests for `civ192-server` (`net-ws`).
//!
//! Verifies:
//! 1. Single-port HTTP `GET /` (compiled static assets & embedded fallback), `GET /api/status` (`Civ #000`),
//!    `GET /api/chronicle`, and `GET /api/version`;
//! 2. Binary WebSocket `/ws` `ObservatoryWatcher`: `ServerWelcome` + 10 Hz `SkyObservation` frames,
//!    strict Fog-of-Astrophysics zero-leakage checks, and read-only `ERR_READ_ONLY_ROLE` command rejection;
//! 3. Binary WebSocket `/ws` `SettlementOperator`: `Heartbeat` -> `HeartbeatAck`, `Dehydrate`,
//!    `EngraveMonolith` (immediately visible in `GET /api/chronicle`), `CommitCircuit` (Qin-1 full-adder),
//!    and `MicroPerturbation`;
//! 4. Operator disconnect -> authoritative `Epoch Wipe` -> operator reconnect receiving
//!    `epoch_wiped_since_client == true` and Chinese wakeup chronicle log;
//! 5. Admin reset (`run_admin_reset` CLI handler): rejects without `--hard`, archives
//!    `chronicle-season-1.json`, resets strictly back to `Civ #000` in Season 2, and reloads cleanly.

use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use epoch_engine::EnvironmentSample;
use futures_util::{SinkExt, StreamExt};
use net_ws::{build_router, run_admin_reset, AdminResetArgs, AppState, ServerConfig};
use protocol_wire::{
    decode_server_frame, encode_client_frame, ClientFrame, ClientRole, CommandPayload,
    LogicGateKind, LogicGateSpec, PerturbationKind, ServerFrame, SignalRef, PROTOCOL_VERSION_V1,
};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message as WsMessage;

const DETERMINISTIC_SEED: &str =
    "0192deadbeefcafe1371411831841911920000112233445566778899aabbccdd";

fn make_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "civ192_net_ws_{label}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp test dir");
    dir
}

struct RunningServer {
    addr: SocketAddr,
    state: Arc<AppState>,
    sim_task: JoinHandle<()>,
    http_task: JoinHandle<()>,
}

impl RunningServer {
    async fn start(config: ServerConfig, spawn_loop: bool) -> Self {
        let state = AppState::initialize(config).expect("initialize AppState");
        let sim_task = if spawn_loop {
            state.spawn_simulation_loop()
        } else {
            tokio::spawn(async {
                std::future::pending::<()>().await;
            })
        };

        let app = build_router(Arc::clone(&state));
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind ephemeral port");
        let addr = listener.local_addr().expect("local addr");
        let http_task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        Self {
            addr,
            state,
            sim_task,
            http_task,
        }
    }

    fn http_url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    fn ws_url(&self) -> String {
        format!("ws://{}/ws", self.addr)
    }

    fn shutdown(self) {
        self.sim_task.abort();
        self.http_task.abort();
    }
}

fn assert_no_astrophysics_leak(raw_payload: &str) {
    for forbidden in [
        "phase_space_blob",
        "pos_x",
        "pos_y",
        "pos_z",
        "vel_x",
        "vel_y",
        "vel_z",
        "stellar_mass",
        "mass_solar",
        "var_pos",
        "var_vel",
        "lyapunov",
    ] {
        assert!(
            !raw_payload.contains(forbidden),
            "Fog of Astrophysics violation: leaked '{forbidden}' in payload: {raw_payload}"
        );
    }
}

async fn recv_next_server_frame(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
) -> ServerFrame {
    let deadline = Duration::from_secs(5);
    tokio::time::timeout(deadline, async {
        loop {
            match ws.next().await {
                Some(Ok(WsMessage::Binary(bytes))) => {
                    return decode_server_frame(&bytes).expect("decode binary ServerFrame");
                }
                Some(Ok(WsMessage::Ping(p))) => {
                    ws.send(WsMessage::Pong(p)).await.expect("pong");
                }
                Some(Ok(WsMessage::Pong(_))) => {}
                Some(Ok(WsMessage::Text(txt))) => {
                    panic!("server violated binary-only WS contract by sending Text frame: {txt}");
                }
                other => panic!("unexpected WS message while waiting for ServerFrame: {other:?}"),
            }
        }
    })
    .await
    .expect("timed out waiting for binary ServerFrame")
}

async fn send_client_frame(
    ws: &mut tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    frame: &ClientFrame,
) {
    let bytes = encode_client_frame(frame).expect("encode ClientFrame");
    ws.send(WsMessage::Binary(bytes))
        .await
        .expect("send binary ClientFrame");
}

#[tokio::test]
async fn e2e_http_endpoints_and_static_mime_serving() {
    let tmp_dir = make_temp_dir("http_static");
    let db_path = tmp_dir.join("universe.db");
    let static_dir = tmp_dir.join("dist");
    fs::create_dir_all(static_dir.join("assets")).expect("create static assets dir");
    fs::write(
        static_dir.join("index.html"),
        "<!doctype html><html><head><title>CIV-192 Observatory</title></head><body>OK</body></html>",
    )
    .expect("write index.html");
    fs::write(static_dir.join("assets/app.js"), "console.log('civ192');").expect("write js");
    fs::write(static_dir.join("assets/style.css"), "body { background: #080b10; }")
        .expect("write css");
    fs::write(
        static_dir.join("assets/icon.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>",
    )
    .expect("write svg");
    fs::write(static_dir.join("assets/core.wasm"), b"\x00asm\x01\x00\x00\x00")
        .expect("write wasm");

    let srv = RunningServer::start(
        ServerConfig {
            bind_addr: "127.0.0.1:0".to_string(),
            db_path: db_path.clone(),
            static_dir: Some(static_dir.clone()),
            updates_dir: None,
            seed_override_hex: Some(DETERMINISTIC_SEED.to_string()),
        },
        false,
    )
    .await;

    let client = reqwest::Client::new();

    // 1. Static root & asset MIME types.
    let root_res = client
        .get(srv.http_url("/"))
        .send()
        .await
        .expect("GET /");
    assert_eq!(root_res.status(), 200);
    assert!(root_res
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("text/html"));
    assert!(root_res.text().await.unwrap().contains("CIV-192 Observatory"));

    for (asset_path, expected_mime) in [
        ("/assets/app.js", "application/javascript"),
        ("/assets/style.css", "text/css"),
        ("/assets/icon.svg", "image/svg+xml"),
        ("/assets/core.wasm", "application/wasm"),
    ] {
        let res = client
            .get(srv.http_url(asset_path))
            .send()
            .await
            .expect("GET static asset");
        assert_eq!(res.status(), 200, "asset {asset_path} must return 200");
        let ct = res
            .headers()
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap();
        assert!(
            ct.starts_with(expected_mime),
            "asset {asset_path}: expected {expected_mime}, got {ct}"
        );
    }

    // 2. GET /api/status (Genesis Zero Civ #000 + Fog of Astrophysics).
    let status_res = client
        .get(srv.http_url("/api/status"))
        .send()
        .await
        .expect("GET /api/status");
    assert_eq!(status_res.status(), 200);
    let status_raw = status_res.text().await.expect("status body");
    assert_no_astrophysics_leak(&status_raw);
    let status: Value = serde_json::from_str(&status_raw).expect("parse status json");
    assert_eq!(status["season_id"], 1);
    assert_eq!(status["epoch_id"], 0);
    assert_eq!(status["civ_number"], 0);
    assert_eq!(status["current_civ_label"], "Civ #000");
    assert_eq!(status["civ_label"], "Civ #000");
    assert_eq!(status["progression_level"], "LEVEL1_COSMIC_STRUCTURE");
    assert_eq!(status["settlements_alive"], 3);
    assert_eq!(status["settlements"].as_array().unwrap().len(), 3);
    assert!(status["time_compression_factor"].as_f64().unwrap() >= 1.0);
    assert_eq!(status["exit_portal_active"], false);

    // 3. GET /api/chronicle.
    let chron_res = client
        .get(srv.http_url("/api/chronicle"))
        .send()
        .await
        .expect("GET /api/chronicle");
    assert_eq!(chron_res.status(), 200);
    let chron_raw = chron_res.text().await.expect("chronicle body");
    assert_no_astrophysics_leak(&chron_raw);
    let chron: Value = serde_json::from_str(&chron_raw).expect("parse chronicle json");
    assert_eq!(chron["season_id"], 1);
    assert_eq!(chron["chronicles"].as_array().unwrap().len(), 0);
    assert_eq!(chron["monoliths"].as_array().unwrap().len(), 0);
    assert_eq!(chron["archived_seasons"].as_array().unwrap().len(), 0);

    // 4. GET /api/version.
    let ver_res = client
        .get(srv.http_url("/api/version"))
        .send()
        .await
        .expect("GET /api/version");
    assert_eq!(ver_res.status(), 200);
    let ver: Value = ver_res.json().await.expect("parse version json");
    assert_eq!(ver["server_version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(ver["protocol_version"], PROTOCOL_VERSION_V1);
    assert_eq!(ver["min_compatible_client_version"], "0.1.0");
    assert_eq!(ver["repository"], "https://github.com/Minorli/civ-192");
    assert_eq!(ver["local_updates_hosted"], false);
    assert_eq!(
        ver["release_manifest_url"],
        "https://github.com/Minorli/civ-192/releases/latest/download/release-manifest.json"
    );
    assert_eq!(
        ver["github_fallback_manifest_url"],
        "https://github.com/Minorli/civ-192/releases/latest/download/release-manifest.json"
    );
    assert_eq!(
        ver["github_latest_api_url"],
        "https://api.github.com/repos/Minorli/civ-192/releases/latest"
    );

    srv.shutdown();
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn e2e_watcher_receives_10hz_sky_zero_leak_and_rejects_write_commands() {
    let tmp_dir = make_temp_dir("watcher_ws");
    let srv = RunningServer::start(
        ServerConfig {
            bind_addr: "127.0.0.1:0".to_string(),
            db_path: tmp_dir.join("universe.db"),
            static_dir: None,
            updates_dir: None,
            seed_override_hex: Some(DETERMINISTIC_SEED.to_string()),
        },
        true,
    )
    .await;

    let (mut ws, _) = tokio_tungstenite::connect_async(srv.ws_url())
        .await
        .expect("connect /ws");

    send_client_frame(
        &mut ws,
        &ClientFrame::ClientHello {
            protocol_version: PROTOCOL_VERSION_V1,
            role: ClientRole::ObservatoryWatcher,
            player_handle: None,
            settlement_id: Some("west-rift".to_string()),
            last_known_epoch_id: None,
        },
    )
    .await;

    // Expect ServerWelcome first.
    match recv_next_server_frame(&mut ws).await {
        ServerFrame::ServerWelcome {
            protocol_version,
            assigned_role,
            season_id,
            epoch_id,
            current_civ_label,
            epoch_wiped_since_client,
            heartbeat_interval_secs,
            ..
        } => {
            assert_eq!(protocol_version, PROTOCOL_VERSION_V1);
            assert_eq!(assigned_role, ClientRole::ObservatoryWatcher);
            assert_eq!(season_id, 1);
            assert_eq!(epoch_id, 0);
            assert_eq!(current_civ_label, "Civ #000");
            assert!(!epoch_wiped_since_client);
            assert_eq!(heartbeat_interval_secs, 15);
        }
        other => panic!("expected ServerWelcome, got {other:?}"),
    }

    // Collect at least 3 live 10 Hz SkyObservation frames for `west-rift` and verify zero leak.
    let mut sky_count = 0usize;
    let mut last_tick = None;
    while sky_count < 3 {
        let frame = recv_next_server_frame(&mut ws).await;
        if let ServerFrame::SkyObservation(ref snap) = frame {
            let serialized = serde_json::to_string(&frame).expect("serialize sky frame");
            assert_no_astrophysics_leak(&serialized);
            assert_eq!(snap.settlement_id, "west-rift");
            assert_eq!(snap.stars.len(), 3);
            if let Some(prev) = last_tick {
                assert!(snap.server_tick >= prev);
            }
            last_tick = Some(snap.server_tick);
            sky_count += 1;
        }
    }

    // Attempt a write command as ObservatoryWatcher -> MUST be rejected with ERR_READ_ONLY_ROLE.
    send_client_frame(
        &mut ws,
        &ClientFrame::ClientCommand {
            client_seq: 99,
            idempotency_key: "watcher-illegal-dehydrate".to_string(),
            payload: CommandPayload::Dehydrate {
                settlement_id: "east-basin".to_string(),
                population_ratio: 0.5,
            },
        },
    )
    .await;

    let mut got_rejection = false;
    for _ in 0..32 {
        if let ServerFrame::CommandAck {
            client_seq,
            accepted,
            code,
            ..
        } = recv_next_server_frame(&mut ws).await
        {
            assert_eq!(client_seq, 99);
            assert!(!accepted);
            assert_eq!(code, "ERR_READ_ONLY_ROLE");
            got_rejection = true;
            break;
        }
    }
    assert!(got_rejection, "watcher must receive ERR_READ_ONLY_ROLE ack");

    let _ = ws.close(None).await;
    srv.shutdown();
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn e2e_operator_heartbeat_dehydrate_monolith_qin1_circuit_and_perturbation() {
    let tmp_dir = make_temp_dir("operator_ws");
    let srv = RunningServer::start(
        ServerConfig {
            bind_addr: "127.0.0.1:0".to_string(),
            db_path: tmp_dir.join("universe.db"),
            static_dir: None,
            updates_dir: None,
            seed_override_hex: Some(DETERMINISTIC_SEED.to_string()),
        },
        false,
    )
    .await;

    let (mut ws, _) = tokio_tungstenite::connect_async(srv.ws_url())
        .await
        .expect("connect /ws");

    send_client_frame(
        &mut ws,
        &ClientFrame::ClientHello {
            protocol_version: PROTOCOL_VERSION_V1,
            role: ClientRole::SettlementOperator,
            player_handle: Some("von-neumann".to_string()),
            settlement_id: Some("east-basin".to_string()),
            last_known_epoch_id: None,
        },
    )
    .await;

    // Drain initial ServerWelcome + SettlementUpdate + SkyObservation.
    assert!(matches!(
        recv_next_server_frame(&mut ws).await,
        ServerFrame::ServerWelcome {
            assigned_role: ClientRole::SettlementOperator,
            ..
        }
    ));
    assert!(matches!(
        recv_next_server_frame(&mut ws).await,
        ServerFrame::SettlementUpdate { .. }
    ));
    assert!(matches!(
        recv_next_server_frame(&mut ws).await,
        ServerFrame::SkyObservation(_)
    ));

    // 1. Heartbeat -> HeartbeatAck.
    send_client_frame(
        &mut ws,
        &ClientFrame::Heartbeat {
            client_timestamp_ms: 1_700_000_000_123,
            echo_nonce: 42_192,
        },
    )
    .await;
    match recv_next_server_frame(&mut ws).await {
        ServerFrame::HeartbeatAck {
            client_timestamp_ms,
            server_timestamp_ms,
            echo_nonce,
        } => {
            assert_eq!(client_timestamp_ms, 1_700_000_000_123);
            assert!(server_timestamp_ms > 0);
            assert_eq!(echo_nonce, 42_192);
        }
        other => panic!("expected HeartbeatAck, got {other:?}"),
    }

    async fn wait_for_ack(
        ws: &mut tokio_tungstenite::WebSocketStream<
            tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
        >,
        expected_seq: u64,
    ) -> ServerFrame {
        for _ in 0..32 {
            let frame = recv_next_server_frame(ws).await;
            if let ServerFrame::CommandAck { client_seq, .. } = frame {
                if client_seq == expected_seq {
                    return frame;
                }
            }
        }
        panic!("did not receive CommandAck for seq {expected_seq}");
    }

    // 2. Dehydrate.
    send_client_frame(
        &mut ws,
        &ClientFrame::ClientCommand {
            client_seq: 1,
            idempotency_key: "op-dehydrate-1".to_string(),
            payload: CommandPayload::Dehydrate {
                settlement_id: "east-basin".to_string(),
                population_ratio: 0.4,
            },
        },
    )
    .await;
    match wait_for_ack(&mut ws, 1).await {
        ServerFrame::CommandAck {
            accepted, code, ..
        } => {
            assert!(accepted);
            assert_eq!(code, "OK");
        }
        _ => unreachable!(),
    }

    // 3. EngraveMonolith -> verify immediately visible in GET /api/chronicle!
    send_client_frame(
        &mut ws,
        &ClientFrame::ClientCommand {
            client_seq: 2,
            idempotency_key: "op-monolith-2".to_string(),
            payload: CommandPayload::EngraveMonolith {
                settlement_id: "east-basin".to_string(),
                stratum_tier: 4,
                title: "Polarization Distance Law Stele".to_string(),
                inscription_payload: "Visible Suns plus Flying Stars equals three outside eclipses.".to_string(),
                coords_lat_deg: 34.2,
                coords_lon_deg: 108.9,
            },
        },
    )
    .await;
    match wait_for_ack(&mut ws, 2).await {
        ServerFrame::CommandAck {
            accepted, code, ..
        } => {
            assert!(accepted);
            assert_eq!(code, "OK");
        }
        _ => unreachable!(),
    }

    let client = reqwest::Client::new();
    let chron: Value = client
        .get(srv.http_url("/api/chronicle"))
        .send()
        .await
        .expect("GET /api/chronicle")
        .json()
        .await
        .expect("parse chronicle");
    let monoliths = chron["monoliths"].as_array().expect("monoliths array");
    assert_eq!(monoliths.len(), 1);
    let m = &monoliths[0];
    assert!(m["id"].is_string());
    assert_eq!(m["civ_number"], 0);
    assert_eq!(m["origin_civ_number"], 0);
    assert_eq!(m["civ_label"], "Civ #000");
    assert_eq!(m["stratum_tier"], 4);
    assert_eq!(m["title"], "Polarization Distance Law Stele");
    assert_eq!(
        m["inscription_payload"],
        "Visible Suns plus Flying Stars equals three outside eclipses."
    );
    assert_eq!(m["settlement_id"], "east-basin");
    assert!((m["weathering_integrity"].as_f64().unwrap() - 1.0).abs() < 1e-5);
    assert!(m["weathering"].as_f64().unwrap().abs() < 1e-5);
    assert!(m["created_at"].is_string());

    // 4. CommitCircuit: canonical Qin-1 Full-Adder (1 + 1 + 1 -> SUM=1, CARRY=1 -> value=3, 15 soldiers).
    let full_adder_gates = vec![
        LogicGateSpec {
            gate_id: 0,
            kind: LogicGateKind::Xor,
            inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
            is_output: false,
        },
        LogicGateSpec {
            gate_id: 1,
            kind: LogicGateKind::And,
            inputs: vec![SignalRef::PrimaryInput(0), SignalRef::PrimaryInput(1)],
            is_output: false,
        },
        LogicGateSpec {
            gate_id: 2,
            kind: LogicGateKind::Xor,
            inputs: vec![SignalRef::GateOutput(0), SignalRef::PrimaryInput(2)],
            is_output: true,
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
            inputs: vec![SignalRef::GateOutput(1), SignalRef::GateOutput(3)],
            is_output: true,
        },
    ];
    send_client_frame(
        &mut ws,
        &ClientFrame::ClientCommand {
            client_seq: 3,
            idempotency_key: "op-qin1-full-adder-3".to_string(),
            payload: CommandPayload::CommitCircuit {
                settlement_id: "east-basin".to_string(),
                formation_id: "qin1-full-adder-111".to_string(),
                register_width: 3,
                primary_inputs: vec![1, 1, 1],
                gates: full_adder_gates,
                eval_cycles: 1,
            },
        },
    )
    .await;
    match wait_for_ack(&mut ws, 3).await {
        ServerFrame::CommandAck {
            accepted,
            code,
            circuit_eval,
            ..
        } => {
            assert!(accepted);
            assert_eq!(code, "OK");
            let eval = circuit_eval.expect("circuit_eval present");
            assert_eq!(eval.formation_id, "qin1-full-adder-111");
            assert_eq!(eval.gate_count, 5);
            assert_eq!(eval.total_soldiers, 15);
            assert_eq!(eval.output_bits, vec![1, 1]);
            assert_eq!(eval.output_unsigned_value, 3);
        }
        _ => unreachable!(),
    }

    // 5. MicroPerturbation (couples directly into 512-bit integrator).
    send_client_frame(
        &mut ws,
        &ClientFrame::ClientCommand {
            client_seq: 4,
            idempotency_key: "op-perturb-4".to_string(),
            payload: CommandPayload::MicroPerturbation {
                settlement_id: "east-basin".to_string(),
                kind: PerturbationKind::DeepNuclearTest,
                intensity_tier: 3,
            },
        },
    )
    .await;
    match wait_for_ack(&mut ws, 4).await {
        ServerFrame::CommandAck {
            accepted, code, ..
        } => {
            assert!(accepted);
            assert_eq!(code, "OK");
        }
        _ => unreachable!(),
    }

    let _ = ws.close(None).await;
    srv.shutdown();
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn e2e_offline_operator_epoch_wipe_and_chinese_wakeup_chronicle() {
    let tmp_dir = make_temp_dir("offline_wipe");
    let srv = RunningServer::start(
        ServerConfig {
            bind_addr: "127.0.0.1:0".to_string(),
            db_path: tmp_dir.join("universe.db"),
            static_dir: None,
            updates_dir: None,
            seed_override_hex: Some(DETERMINISTIC_SEED.to_string()),
        },
        false,
    )
    .await;

    // Step 1: Operator connects in Epoch 0 (Civ #000) and then disconnects -> stored in dry vault.
    {
        let (mut ws, _) = tokio_tungstenite::connect_async(srv.ws_url())
            .await
            .expect("connect /ws");
        send_client_frame(
            &mut ws,
            &ClientFrame::ClientHello {
                protocol_version: PROTOCOL_VERSION_V1,
                role: ClientRole::SettlementOperator,
                player_handle: Some("wang-miao".to_string()),
                settlement_id: Some("east-basin".to_string()),
                last_known_epoch_id: None,
            },
        )
        .await;

        match recv_next_server_frame(&mut ws).await {
            ServerFrame::ServerWelcome {
                epoch_id,
                current_civ_label,
                epoch_wiped_since_client,
                wakeup_chronicle_log,
                ..
            } => {
                assert_eq!(epoch_id, 0);
                assert_eq!(current_civ_label, "Civ #000");
                assert!(!epoch_wiped_since_client);
                assert!(wakeup_chronicle_log.is_none());
            }
            other => panic!("expected initial ServerWelcome, got {other:?}"),
        }

        ws.close(None).await.expect("close ws");
        drop(ws);
    }

    // Give disconnect cleanup handler a brief moment to fold the offline roll into SQLite.
    tokio::time::sleep(Duration::from_millis(120)).await;

    // Step 2: Drive an authoritative Epoch Wipe through production `step_simulation_with_env`.
    let site_ids = ["east-basin", "west-rift", "polar-abyss"];
    let lethal_env: Vec<(String, EnvironmentSample)> = site_ids
        .iter()
        .map(|id| {
            (
                (*id).to_string(),
                EnvironmentSample {
                    sim_time_years: 12.0,
                    surface_temp_kelvin: 1_450.0,
                    surface_radiative_flux_wm2: 18_000.0,
                    effective_gravity_vec: [0.0, 0.0, -9.81],
                    near_sun_count: 2,
                    flying_star_count: 1,
                    eclipsed_count: 0,
                    max_colinearity_cos: 0.2,
                    roche_ratio_max: 0.25,
                    stationary_omen: false,
                    local_lyapunov_estimate: 0.31,
                },
            )
        })
        .collect();

    // Extinguish all surface settlements across several ticks.
    for step in 0..8 {
        let mut env = lethal_env.clone();
        for (_, sample) in &mut env {
            sample.sim_time_years = 12.0 + (step as f64) * 0.5;
        }
        srv.state
            .step_simulation_with_env(60.0, Some(env))
            .await
            .expect("lethal wipe tick");
    }

    // Now cool the planet back into habitable bounds -> triggers Epoch Wipe & rebirth into Epoch 1 (Civ #001).
    let habitable_env: Vec<(String, EnvironmentSample)> = site_ids
        .iter()
        .map(|id| {
            (
                (*id).to_string(),
                EnvironmentSample {
                    sim_time_years: 25.0,
                    surface_temp_kelvin: 290.0,
                    surface_radiative_flux_wm2: 1_361.0,
                    effective_gravity_vec: [0.0, 0.0, -9.81],
                    near_sun_count: 1,
                    flying_star_count: 2,
                    eclipsed_count: 0,
                    max_colinearity_cos: 0.1,
                    roche_ratio_max: 0.05,
                    stationary_omen: false,
                    local_lyapunov_estimate: 0.18,
                },
            )
        })
        .collect();
    let wipe_outcome = srv
        .state
        .step_simulation_with_env(10.0, Some(habitable_env))
        .await
        .expect("cooling recovery wipe tick");
    assert!(
        wipe_outcome.epoch_wiped,
        "cooling after total surface extinction must trigger authoritative Epoch Wipe"
    );

    let post_wipe_status = srv.state.public_status().await;
    assert_eq!(post_wipe_status.epoch_id, 1);
    assert_eq!(post_wipe_status.civ_number, 1);
    assert_eq!(post_wipe_status.current_civ_label, "Civ #001");

    // Step 3: Operator reconnects with `last_known_epoch_id = Some(0)` -> receives wipe flag + Chinese wakeup chronicle!
    let (mut ws2, _) = tokio_tungstenite::connect_async(srv.ws_url())
        .await
        .expect("reconnect /ws");
    send_client_frame(
        &mut ws2,
        &ClientFrame::ClientHello {
            protocol_version: PROTOCOL_VERSION_V1,
            role: ClientRole::SettlementOperator,
            player_handle: Some("wang-miao".to_string()),
            settlement_id: Some("east-basin".to_string()),
            last_known_epoch_id: Some(0),
        },
    )
    .await;

    match recv_next_server_frame(&mut ws2).await {
        ServerFrame::ServerWelcome {
            epoch_id,
            current_civ_label,
            epoch_wiped_since_client,
            wakeup_chronicle_log,
            ..
        } => {
            assert_eq!(epoch_id, 1);
            assert_eq!(current_civ_label, "Civ #001");
            assert!(
                epoch_wiped_since_client,
                "returning client from epoch 0 must see epoch_wiped_since_client == true"
            );
            let log = wakeup_chronicle_log.expect("Chinese wakeup chronicle log must be present");
            assert!(log.contains("east-basin"), "unexpected log: {log}");
            assert!(log.contains("三体时"), "expected Chinese wakeup log, got: {log}");
            assert!(log.contains("Civ #001"), "expected Civ #001 in log, got: {log}");
        }
        other => panic!("expected reconnect ServerWelcome, got {other:?}"),
    }

    let _ = ws2.close(None).await;
    srv.shutdown();
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn e2e_admin_reset_archives_season_1_and_resets_strictly_to_civ_000() {
    let tmp_dir = make_temp_dir("admin_reset");
    let db_path = tmp_dir.join("universe.db");
    let archive_dir = tmp_dir.join("archives");

    // Seed Season 1 with a monolith & chronicle via live server runtime, then shut down.
    {
        let srv = RunningServer::start(
            ServerConfig {
                bind_addr: "127.0.0.1:0".to_string(),
                db_path: db_path.clone(),
                static_dir: None,
                updates_dir: None,
                seed_override_hex: Some(DETERMINISTIC_SEED.to_string()),
            },
            false,
        )
        .await;

        let ack = srv
            .state
            .execute_operator_command(
                10,
                "season1-monolith",
                CommandPayload::EngraveMonolith {
                    settlement_id: "east-basin".to_string(),
                    stratum_tier: 5,
                    title: "Season One Final Testament".to_string(),
                    inscription_payload: "The three-body problem admits no closed-form solution.".to_string(),
                    coords_lat_deg: 34.2,
                    coords_lon_deg: 108.9,
                },
            )
            .await;
        assert!(matches!(
            ack,
            ServerFrame::CommandAck { accepted: true, .. }
        ));
        srv.shutdown();
    }

    // 1. Omitting `--hard` must fail cleanly.
    let err = run_admin_reset(
        &db_path,
        &AdminResetArgs {
            hard: false,
            seed: None,
            keep_relic: true,
            archive_dir: Some(archive_dir.clone()),
        },
    )
    .expect_err("admin reset without --hard must fail");
    assert!(err.to_string().contains("--hard"));

    // 2. Hard reset with deterministic seed + `--keep-relic`.
    let report = run_admin_reset(
        &db_path,
        &AdminResetArgs {
            hard: true,
            seed: Some("9F4A00112233445566778899AABBCCDD".to_string()),
            keep_relic: true,
            archive_dir: Some(archive_dir.clone()),
        },
    )
    .expect("admin reset --hard succeeds");

    assert_eq!(report.previous_season_id, 1);
    assert_eq!(report.new_season_id, 2);
    assert_eq!(report.new_civ_label, "Civ #000");
    assert!(report.relic_preserved);

    // 3. Verify `chronicle-season-1.json` exists and omits all 512-bit private vectors.
    let archive_file = archive_dir.join("chronicle-season-1.json");
    assert!(archive_file.exists(), "expected {}", archive_file.display());
    let archive_text = fs::read_to_string(&archive_file).expect("read archive file");
    assert_no_astrophysics_leak(&archive_text);
    assert!(archive_text.contains("Season One Final Testament"));

    // 4. Restart server on the reset DB and confirm Season 2 starts cleanly at Civ #000.
    let srv2 = RunningServer::start(
        ServerConfig {
            bind_addr: "127.0.0.1:0".to_string(),
            db_path: db_path.clone(),
            static_dir: None,
            updates_dir: None,
            seed_override_hex: None,
        },
        false,
    )
    .await;

    let client = reqwest::Client::new();
    let status: Value = client
        .get(srv2.http_url("/api/status"))
        .send()
        .await
        .expect("GET /api/status")
        .json()
        .await
        .expect("parse status");
    assert_eq!(status["season_id"], 2);
    assert_eq!(status["epoch_id"], 0);
    assert_eq!(status["civ_number"], 0);
    assert_eq!(status["current_civ_label"], "Civ #000");

    let chron: Value = client
        .get(srv2.http_url("/api/chronicle"))
        .send()
        .await
        .expect("GET /api/chronicle")
        .json()
        .await
        .expect("parse chronicle");
    assert_eq!(chron["season_id"], 2);
    assert_eq!(chron["archived_seasons"].as_array().unwrap().len(), 1);
    assert_eq!(chron["archived_seasons"][0]["season_id"], 1);
    assert_eq!(chron["monoliths"].as_array().unwrap().len(), 1);
    assert_eq!(chron["monoliths"][0]["is_cross_season_relic"], true);
    assert_eq!(chron["monoliths"][0]["stratum_tier"], 9);

    srv2.shutdown();
    let _ = fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn e2e_local_updates_manifest_rewrite_streaming_and_traversal_rejection() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let tmp_dir = make_temp_dir("local_updates");
    let db_path = tmp_dir.join("universe.db");
    let updates_dir = tmp_dir.join("updates");
    fs::create_dir_all(&updates_dir).expect("create updates dir");

    let zip_bytes = b"PK\x03\x04civ192-local-client-windows-archive-payload-0192".to_vec();
    let sums_bytes = b"deadbeef  civ192-client-windows-x86_64.zip\n".to_vec();
    fs::write(updates_dir.join("civ192-client-windows-x86_64.zip"), &zip_bytes)
        .expect("write zip");
    fs::write(updates_dir.join("SHA256SUMS.txt"), &sums_bytes).expect("write sha256sums");

    let manifest = serde_json::json!({
        "version": "0.2.0",
        "assets": {
            "windows-x86_64": {
                "filename": "civ192-client-windows-x86_64.zip",
                "url": "https://github.com/Minorli/civ-192/releases/download/v0.2.0/civ192-client-windows-x86_64.zip",
                "sha256": "deadbeef"
            },
            "macos-universal": {
                "filename": "civ192-client-macos-universal.dmg",
                "url": "https://github.com/Minorli/civ-192/releases/download/v0.2.0/civ192-client-macos-universal.dmg",
                "sha256": "cafebabe"
            }
        }
    });
    fs::write(
        updates_dir.join("release-manifest.json"),
        serde_json::to_vec_pretty(&manifest).expect("serialize manifest"),
    )
    .expect("write release-manifest.json");

    // Deliberately leave `updates_dir: None` so it defaults to `<parent_of_db_path>/updates`.
    let srv = RunningServer::start(
        ServerConfig {
            bind_addr: "127.0.0.1:0".to_string(),
            db_path: db_path.clone(),
            static_dir: None,
            updates_dir: None,
            seed_override_hex: Some(DETERMINISTIC_SEED.to_string()),
        },
        false,
    )
    .await;

    assert_eq!(srv.state.updates_dir(), updates_dir.as_path());

    let client = reqwest::Client::new();

    // 1. GET /api/version switches to local manifest while keeping GitHub fallback URL.
    let ver: Value = client
        .get(srv.http_url("/api/version"))
        .send()
        .await
        .expect("GET /api/version")
        .json()
        .await
        .expect("parse version");
    assert_eq!(ver["local_updates_hosted"], true);
    assert_eq!(ver["release_manifest_url"], "/updates/release-manifest.json");
    assert_eq!(
        ver["github_fallback_manifest_url"],
        "https://github.com/Minorli/civ-192/releases/latest/download/release-manifest.json"
    );

    // 2. GET /updates/release-manifest.json rewrites only locally present assets.
    let manifest_res = client
        .get(srv.http_url("/updates/release-manifest.json"))
        .send()
        .await
        .expect("GET /updates/release-manifest.json");
    assert_eq!(manifest_res.status(), 200);
    assert!(manifest_res
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("application/json"));
    let served_manifest: Value = manifest_res.json().await.expect("parse served manifest");
    assert_eq!(
        served_manifest["assets"]["windows-x86_64"]["url"],
        "/updates/civ192-client-windows-x86_64.zip"
    );
    assert_eq!(
        served_manifest["assets"]["windows-x86_64"]["server_relative_url"],
        "/updates/civ192-client-windows-x86_64.zip"
    );
    assert_eq!(
        served_manifest["assets"]["macos-universal"]["url"],
        "https://github.com/Minorli/civ-192/releases/download/v0.2.0/civ192-client-macos-universal.dmg"
    );
    assert!(served_manifest["assets"]["macos-universal"]
        .get("server_relative_url")
        .is_none());

    // 3. GET /updates/civ192-client-windows-x86_64.zip streams exact bytes + headers.
    let zip_res = client
        .get(srv.http_url("/updates/civ192-client-windows-x86_64.zip"))
        .send()
        .await
        .expect("GET update zip");
    assert_eq!(zip_res.status(), 200);
    assert_eq!(
        zip_res
            .headers()
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap(),
        "application/octet-stream"
    );
    assert_eq!(
        zip_res
            .headers()
            .get("content-length")
            .unwrap()
            .to_str()
            .unwrap(),
        zip_bytes.len().to_string()
    );
    let body = zip_res.bytes().await.expect("read zip bytes");
    assert_eq!(body.as_ref(), zip_bytes.as_slice());

    // 4. GET /updates/SHA256SUMS.txt serves text/plain with exact Content-Length.
    let sums_res = client
        .get(srv.http_url("/updates/SHA256SUMS.txt"))
        .send()
        .await
        .expect("GET SHA256SUMS.txt");
    assert_eq!(sums_res.status(), 200);
    assert!(sums_res
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap()
        .starts_with("text/plain"));
    assert_eq!(
        sums_res.bytes().await.expect("read sums").as_ref(),
        sums_bytes.as_slice()
    );

    // 5. Path traversal and disallowed extensions MUST be strictly rejected (400/403/404).
    for raw_target in [
        "/updates/../universe.db",
        "/updates/%2e%2e/universe.db",
        "/updates/..%5cuniverse.db",
        "/updates/universe.db",
    ] {
        let mut stream = tokio::net::TcpStream::connect(srv.addr)
            .await
            .expect("connect raw TCP");
        let req = format!(
            "GET {raw_target} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(req.as_bytes()).await.expect("send raw HTTP");
        let mut resp_buf = String::new();
        stream.read_to_string(&mut resp_buf).await.expect("read raw HTTP");
        let status_line = resp_buf.lines().next().unwrap_or("");
        assert!(
            status_line.contains(" 400 ")
                || status_line.contains(" 403 ")
                || status_line.contains(" 404 "),
            "expected 400/403/404 for {raw_target}, got: {status_line}"
        );
    }

    srv.shutdown();
    let _ = fs::remove_dir_all(&tmp_dir);
}
