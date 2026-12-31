//! Single-port (`:9192`) Axum HTTP + Binary WebSocket gateway for `civ192-server`.
//!
//! Routes:
//! - `GET /api/status`    : Public universe & settlement status (zero 512-bit leakage)
//! - `GET /api/chronicle` : Public chronicle, deep-crust monoliths & archived seasons
//! - `GET /api/version`   : Dual-channel client compatibility & GitHub Release update manifest
//! - `GET /updates/*path` : Optional locally hosted client update artifacts & manifest rewriter
//! - `GET /ws`            : Binary WebSocket (Opcode `0x02` MessagePack only) + 15s keepalive Ping
//! - `GET /` & `/*path`   : Compiled `client-observatory/dist` assets or embedded fallback page

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path as AxumPath, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{stream, SinkExt, StreamExt};
use heritage_vault::ArchivedSeasonSummary;
use protocol_wire::{
    decode_client_frame, encode_server_frame, format_civ_label, ClientFrame, ClientRole,
    ServerFrame, HEARTBEAT_INTERVAL_SECS, PROTOCOL_VERSION_V1,
};
use serde::Serialize;
use tokio::io::AsyncReadExt;
use tokio::sync::broadcast::error::RecvError;
use tower_http::cors::CorsLayer;
use tracing::{debug, info, warn};

use crate::runtime::{now_unix_millis, AppState, DEFAULT_SETTLEMENT_ID};

const MAX_CHRONICLE_API_ITEMS: usize = 256;
const HANDSHAKE_TIMEOUT_SECS: u64 = 15;
const MIN_COMPATIBLE_CLIENT_VERSION: &str = "0.1.0";
const REPOSITORY_URL: &str = "https://github.com/Minorli/civ-192";
const DEFAULT_RELEASE_MANIFEST_URL: &str =
    "https://github.com/Minorli/civ-192/releases/latest/download/release-manifest.json";
const GITHUB_LATEST_API_URL: &str =
    "https://api.github.com/repos/Minorli/civ-192/releases/latest";
const LOCAL_RELEASE_MANIFEST_URL: &str = "/updates/release-manifest.json";
const RELEASE_MANIFEST_FILENAME: &str = "release-manifest.json";
const UPDATE_STREAM_CHUNK_BYTES: usize = 64 * 1024;
const ALLOWED_UPDATE_EXTENSIONS: &[&str] = &[".tar.gz", ".json", ".zip", ".dmg", ".txt", ".sha256"];

/// Builds the complete single-port Axum router serving HTTP APIs, optional local client
/// updates under `/updates/*path`, Binary WebSocket `/ws`, and `client-observatory` static assets.
pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/status", get(handle_api_status))
        .route("/api/chronicle", get(handle_api_chronicle))
        .route("/api/version", get(handle_api_version))
        .route("/updates/*path", get(handle_local_update_asset))
        .route("/ws", get(handle_ws_upgrade))
        .route("/", get(handle_static_root))
        .route("/*path", get(handle_static_path))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn handle_api_status(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let status = state.public_status().await;
    Json(status)
}

#[derive(Debug, Serialize)]
struct ApiChronicleEntry {
    epoch_id: u64,
    civ_number: u64,
    civ_label: String,
    event_code: String,
    outcome: String,
    headline: String,
    summary: String,
    detail: String,
    sim_time_years: f64,
    recorded_at_utc: String,
}

#[derive(Debug, Serialize)]
struct ApiMonolithEntry {
    id: String,
    numeric_id: i64,
    monolith_id: i64,
    civ_number: u64,
    origin_civ_number: u64,
    civ_label: String,
    stratum_tier: u8,
    title: String,
    inscription_payload: String,
    settlement_id: String,
    coords_lat_deg: f32,
    coords_lon_deg: f32,
    weathering_integrity: f32,
    weathering: f32,
    discovered_in_current_epoch: bool,
    is_cross_season_relic: bool,
    created_at: String,
}

#[derive(Debug, Serialize)]
struct ApiPioneerEntry {
    player_handle: String,
    honor_title: String,
    title: String,
    achievement_code: String,
    milestone: String,
    origin_civ_number: u64,
    civ_number: u64,
    civ_label: String,
    contributions_count: u64,
    recorded_at_utc: String,
}

#[derive(Debug, Serialize)]
struct ApiChroniclePayload {
    season_id: u64,
    species_memory_baseline: f32,
    chronicles: Vec<ApiChronicleEntry>,
    monoliths: Vec<ApiMonolithEntry>,
    pioneers: Vec<ApiPioneerEntry>,
    archived_seasons: Vec<ArchivedSeasonSummary>,
}

async fn handle_api_chronicle(State(state): State<Arc<AppState>>) -> Response {
    match state.public_chronicle(MAX_CHRONICLE_API_ITEMS).await {
        Ok(data) => {
            let chronicles = data
                .chronicles
                .into_iter()
                .map(|c| ApiChronicleEntry {
                    epoch_id: c.epoch_id,
                    civ_number: c.civ_number,
                    civ_label: format_civ_label(c.civ_number),
                    outcome: c.event_code.clone(),
                    event_code: c.event_code,
                    summary: c.headline.clone(),
                    headline: c.headline,
                    detail: c.detail,
                    sim_time_years: c.sim_time_years,
                    recorded_at_utc: c.recorded_at_utc,
                })
                .collect();

            let monoliths = data
                .monoliths
                .into_iter()
                .map(|m| {
                    let weathering = (1.0 - m.weathering_integrity).clamp(0.0, 1.0);
                    ApiMonolithEntry {
                        id: m.id.to_string(),
                        numeric_id: m.id,
                        monolith_id: m.id,
                        civ_number: m.origin_civ_number,
                        origin_civ_number: m.origin_civ_number,
                        civ_label: format_civ_label(m.origin_civ_number),
                        stratum_tier: m.stratum_tier,
                        title: m.title,
                        inscription_payload: m.inscription_payload,
                        settlement_id: m.settlement_id,
                        coords_lat_deg: m.coords_lat_deg,
                        coords_lon_deg: m.coords_lon_deg,
                        weathering_integrity: m.weathering_integrity,
                        weathering,
                        discovered_in_current_epoch: m.discovered_in_current_epoch,
                        is_cross_season_relic: m.is_cross_season_relic,
                        created_at: m.created_at_utc,
                    }
                })
                .collect();

            let pioneers = data
                .pioneers
                .into_iter()
                .map(|p| ApiPioneerEntry {
                    player_handle: p.player_handle,
                    title: p.honor_title.clone(),
                    honor_title: p.honor_title,
                    milestone: p.achievement_code.clone(),
                    achievement_code: p.achievement_code,
                    civ_number: p.origin_civ_number,
                    origin_civ_number: p.origin_civ_number,
                    civ_label: format_civ_label(p.origin_civ_number),
                    contributions_count: p.contributions_count,
                    recorded_at_utc: p.recorded_at_utc,
                })
                .collect();

            Json(ApiChroniclePayload {
                season_id: data.season_id,
                species_memory_baseline: data.species_memory_baseline,
                chronicles,
                monoliths,
                pioneers,
                archived_seasons: data.archived_seasons,
            })
            .into_response()
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "ERR_CHRONICLE_QUERY",
                "message": err.to_string(),
            })),
        )
            .into_response(),
    }
}

#[derive(Debug, Serialize)]
struct ApiVersionPayload {
    server_version: &'static str,
    protocol_version: u16,
    min_compatible_client_version: &'static str,
    latest_known_client_version: String,
    repository: &'static str,
    local_updates_hosted: bool,
    release_manifest_url: String,
    github_fallback_manifest_url: &'static str,
    github_latest_api_url: &'static str,
    download_mirror_prefix: Option<String>,
}

async fn handle_api_version(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let latest_known_client_version = std::env::var("CIV192_LATEST_CLIENT_VERSION")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());

    let local_manifest_path = state.updates_dir().join(RELEASE_MANIFEST_FILENAME);
    let local_updates_hosted = local_manifest_path.is_file();

    let explicit_manifest_url = std::env::var("CIV192_UPDATE_MANIFEST_URL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let release_manifest_url = explicit_manifest_url.unwrap_or_else(|| {
        if local_updates_hosted {
            LOCAL_RELEASE_MANIFEST_URL.to_string()
        } else {
            DEFAULT_RELEASE_MANIFEST_URL.to_string()
        }
    });

    let download_mirror_prefix = std::env::var("CIV192_UPDATE_MIRROR_PREFIX")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    Json(ApiVersionPayload {
        server_version: env!("CARGO_PKG_VERSION"),
        protocol_version: PROTOCOL_VERSION_V1,
        min_compatible_client_version: MIN_COMPATIBLE_CLIENT_VERSION,
        latest_known_client_version,
        repository: REPOSITORY_URL,
        local_updates_hosted,
        release_manifest_url,
        github_fallback_manifest_url: DEFAULT_RELEASE_MANIFEST_URL,
        github_latest_api_url: GITHUB_LATEST_API_URL,
        download_mirror_prefix,
    })
}

async fn handle_local_update_asset(
    State(state): State<Arc<AppState>>,
    AxumPath(req_path): AxumPath<String>,
) -> Response {
    let Some((clean_rel, clean_rel_str)) = sanitize_update_rel_path(&req_path) else {
        return StatusCode::BAD_REQUEST.into_response();
    };

    let base_dir = state.updates_dir();
    let Ok(canon_base) = std::fs::canonicalize(base_dir) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let joined = canon_base.join(&clean_rel);
    if !joined.exists() {
        return StatusCode::NOT_FOUND.into_response();
    }

    let Ok(canon_target) = std::fs::canonicalize(&joined) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !canon_target.starts_with(&canon_base) {
        return StatusCode::FORBIDDEN.into_response();
    }

    let Ok(metadata) = tokio::fs::metadata(&canon_target).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !metadata.is_file() {
        return StatusCode::NOT_FOUND.into_response();
    }

    if clean_rel_str == RELEASE_MANIFEST_FILENAME {
        let Ok(raw_bytes) = tokio::fs::read(&canon_target).await else {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        };
        let payload = match std::str::from_utf8(&raw_bytes)
            .ok()
            .and_then(|txt| rewrite_release_manifest_for_local_host(txt, &canon_base))
        {
            Some(rewritten) => rewritten,
            None => {
                warn!("release-manifest.json could not be parsed for local URL rewriting; serving raw bytes");
                raw_bytes
            }
        };
        let content_len = payload.len();
        let mut resp = (StatusCode::OK, payload).into_response();
        resp.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json; charset=utf-8"),
        );
        if let Ok(len_val) = HeaderValue::from_str(&content_len.to_string()) {
            resp.headers_mut().insert(header::CONTENT_LENGTH, len_val);
        }
        resp.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        return resp;
    }

    let Ok(file) = tokio::fs::File::open(&canon_target).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let file_len = metadata.len();
    let mime = update_mime_type(&clean_rel_str);
    let max_bytes_per_sec = state
        .updates_max_mbps()
        .map(|mbps| mbps * 1_000_000.0 / 8.0);

    let stream_state = (file, max_bytes_per_sec, tokio::time::Instant::now());
    let body_stream = stream::unfold(
        stream_state,
        |(mut f, rate_bps, mut next_allowed)| async move {
            let mut buf = vec![0u8; UPDATE_STREAM_CHUNK_BYTES];
            match f.read(&mut buf).await {
                Ok(0) => None,
                Ok(n) => {
                    buf.truncate(n);
                    if let Some(bps) = rate_bps {
                        let now = tokio::time::Instant::now();
                        if next_allowed > now {
                            tokio::time::sleep(next_allowed - now).await;
                        }
                        let chunk_delay = Duration::from_secs_f64((n as f64) / bps);
                        next_allowed = tokio::time::Instant::now() + chunk_delay;
                    }
                    Some((
                        Ok::<Vec<u8>, std::io::Error>(buf),
                        (f, rate_bps, next_allowed),
                    ))
                }
                Err(err) => Some((Err(err), (f, rate_bps, next_allowed))),
            }
        },
    );

    let mut resp = Response::new(Body::from_stream(body_stream));
    *resp.status_mut() = StatusCode::OK;
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    if let Ok(len_val) = HeaderValue::from_str(&file_len.to_string()) {
        resp.headers_mut().insert(header::CONTENT_LENGTH, len_val);
    }
    resp
}

fn sanitize_update_rel_path(raw: &str) -> Option<(PathBuf, String)> {
    if raw.is_empty()
        || raw.contains('\0')
        || raw.contains('\\')
        || raw.starts_with('/')
        || raw.ends_with('/')
        || raw.contains("..")
    {
        return None;
    }

    let mut clean_path = PathBuf::new();
    let mut parts: Vec<&str> = Vec::new();
    for segment in raw.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return None;
        }
        let mut comps = Path::new(segment).components();
        match (comps.next(), comps.next()) {
            (Some(Component::Normal(_)), None) => {
                clean_path.push(segment);
                parts.push(segment);
            }
            _ => return None,
        }
    }

    let file_name = parts.last()?.to_ascii_lowercase();
    if !ALLOWED_UPDATE_EXTENSIONS
        .iter()
        .any(|ext| file_name.ends_with(ext))
    {
        return None;
    }

    Some((clean_path, parts.join("/")))
}

fn rewrite_release_manifest_for_local_host(raw: &str, canon_base: &Path) -> Option<Vec<u8>> {
    let mut doc: serde_json::Value = serde_json::from_str(raw).ok()?;
    if let Some(assets) = doc.get_mut("assets").and_then(|v| v.as_object_mut()) {
        for (_key, entry) in assets.iter_mut() {
            let Some(obj) = entry.as_object_mut() else {
                continue;
            };
            let Some(filename) = obj.get("filename").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some((clean_rel, clean_rel_str)) = sanitize_update_rel_path(filename) else {
                continue;
            };
            let candidate = canon_base.join(&clean_rel);
            let Ok(canon_asset) = std::fs::canonicalize(&candidate) else {
                continue;
            };
            if canon_asset.starts_with(canon_base) && canon_asset.is_file() {
                let local_url = format!("/updates/{clean_rel_str}");
                obj.insert(
                    "server_relative_url".to_string(),
                    serde_json::Value::String(local_url.clone()),
                );
                obj.insert("url".to_string(), serde_json::Value::String(local_url));
            }
        }
    }
    serde_json::to_vec(&doc).ok()
}

fn update_mime_type(rel_path: &str) -> &'static str {
    let lower = rel_path.to_ascii_lowercase();
    if lower.ends_with(".zip") || lower.ends_with(".dmg") || lower.ends_with(".tar.gz") {
        "application/octet-stream"
    } else if lower.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if lower.ends_with(".txt") || lower.ends_with(".sha256") {
        "text/plain; charset=utf-8"
    } else {
        "application/octet-stream"
    }
}

async fn handle_ws_upgrade(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| serve_ws_connection(socket, state))
}

struct SessionState {
    role: ClientRole,
    player_handle: Option<String>,
    settlement_id: String,
}

async fn send_binary_frame(
    sender: &mut futures_util::stream::SplitSink<WebSocket, Message>,
    frame: &ServerFrame,
) -> bool {
    match encode_server_frame(frame) {
        Ok(bytes) => sender.send(Message::Binary(bytes)).await.is_ok(),
        Err(err) => {
            warn!(error = %err, "Failed to encode ServerFrame into MessagePack binary");
            false
        }
    }
}

async fn serve_ws_connection(socket: WebSocket, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    // Step 1: Await initial binary `ClientFrame::ClientHello` within handshake timeout.
    let hello = match tokio::time::timeout(
        Duration::from_secs(HANDSHAKE_TIMEOUT_SECS),
        read_initial_hello(&mut sender, &mut receiver),
    )
    .await
    {
        Ok(Some(hello)) => hello,
        Ok(None) => return,
        Err(_) => {
            let _ = sender
                .send(Message::Close(Some(CloseFrame {
                    code: 1008,
                    reason: "ClientHello handshake timed out".into(),
                })))
                .await;
            return;
        }
    };

    let (protocol_version, role, player_handle, req_settlement, last_known_epoch_id) = hello;
    if protocol_version != PROTOCOL_VERSION_V1 {
        let _ = sender
            .send(Message::Close(Some(CloseFrame {
                code: 1002,
                reason: format!(
                    "Unsupported protocol version {protocol_version} (expected {PROTOCOL_VERSION_V1})"
                )
                .into(),
            })))
            .await;
        return;
    }

    let clean_handle = player_handle
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty());

    // Subscribe before fetching initial snapshot so no broadcast events are missed.
    let mut sky_rx = state.sky_tx.subscribe();
    let mut settlement_rx = state.settlement_tx.subscribe();
    let mut event_rx = state.event_tx.subscribe();

    state.register_role(role);
    let handshake = state
        .handle_client_hello(
            role,
            clean_handle.as_deref(),
            req_settlement.as_deref(),
            last_known_epoch_id,
        )
        .await;

    let mut session = SessionState {
        role,
        player_handle: clean_handle,
        settlement_id: handshake.resolved_settlement_id,
    };

    info!(
        role = ?session.role,
        settlement_id = %session.settlement_id,
        has_handle = session.player_handle.is_some(),
        "Binary WebSocket client authenticated"
    );

    // Send ServerWelcome -> initial SettlementUpdate -> initial SkyObservation.
    let mut link_alive = send_binary_frame(&mut sender, &handshake.welcome).await
        && send_binary_frame(&mut sender, &handshake.settlements_frame).await;
    if link_alive {
        if let Some(sky) = handshake.initial_sky {
            link_alive = send_binary_frame(&mut sender, &ServerFrame::SkyObservation(sky)).await;
        }
    }

    if link_alive {
        let mut ping_interval =
            tokio::time::interval(Duration::from_secs(u64::from(HEARTBEAT_INTERVAL_SECS)));
        ping_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        // Consume immediate first tick so first server Ping fires after 15 seconds.
        ping_interval.tick().await;

        loop {
            tokio::select! {
                _ = ping_interval.tick() => {
                    if sender.send(Message::Ping(b"civ192-ping".to_vec())).await.is_err() {
                        break;
                    }
                }
                sky_msg = sky_rx.recv() => {
                    match sky_msg {
                        Ok(sky_map) => {
                            let snap = sky_map
                                .get(&session.settlement_id)
                                .or_else(|| sky_map.get(DEFAULT_SETTLEMENT_ID))
                                .or_else(|| sky_map.values().next());
                            if let Some(s) = snap {
                                if !send_binary_frame(&mut sender, &ServerFrame::SkyObservation(s.clone())).await {
                                    break;
                                }
                            }
                        }
                        Err(RecvError::Lagged(skipped)) => {
                            debug!(skipped, "WebSocket subscriber lagged on sky broadcast");
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
                settlement_msg = settlement_rx.recv() => {
                    match settlement_msg {
                        Ok(frame) => {
                            if !send_binary_frame(&mut sender, frame.as_ref()).await {
                                break;
                            }
                        }
                        Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => break,
                    }
                }
                event_msg = event_rx.recv() => {
                    match event_msg {
                        Ok(frame) => {
                            if !send_binary_frame(&mut sender, frame.as_ref()).await {
                                break;
                            }
                        }
                        Err(RecvError::Lagged(_)) => {}
                        Err(RecvError::Closed) => break,
                    }
                }
                inbound = receiver.next() => {
                    match inbound {
                        Some(Ok(Message::Binary(bytes))) => {
                            match decode_client_frame(&bytes) {
                                Ok(ClientFrame::Heartbeat { client_timestamp_ms, echo_nonce }) => {
                                    let ack = ServerFrame::HeartbeatAck {
                                        client_timestamp_ms,
                                        server_timestamp_ms: now_unix_millis(),
                                        echo_nonce,
                                    };
                                    if !send_binary_frame(&mut sender, &ack).await {
                                        break;
                                    }
                                }
                                Ok(ClientFrame::ClientCommand {
                                    client_seq,
                                    idempotency_key,
                                    payload,
                                }) => {
                                    let ack = if session.role == ClientRole::ObservatoryWatcher {
                                        ServerFrame::CommandAck {
                                            client_seq,
                                            accepted: false,
                                            code: "ERR_READ_ONLY_ROLE".to_string(),
                                            message: "OBSERVATORY_WATCHER sessions are read-only; reconnect as SETTLEMENT_OPERATOR to issue commands.".to_string(),
                                            circuit_eval: None,
                                            calendar_forecast: None,
                                        }
                                    } else {
                                        state
                                            .execute_operator_command(
                                                client_seq,
                                                &idempotency_key,
                                                session.player_handle.as_deref(),
                                                payload,
                                            )
                                            .await
                                    };
                                    if !send_binary_frame(&mut sender, &ack).await {
                                        break;
                                    }
                                }
                                Ok(ClientFrame::ClientHello {
                                    protocol_version: next_ver,
                                    role: next_role,
                                    player_handle: next_handle,
                                    settlement_id: next_settlement,
                                    last_known_epoch_id: next_epoch,
                                }) => {
                                    if next_ver != PROTOCOL_VERSION_V1 {
                                        let _ = sender
                                            .send(Message::Close(Some(CloseFrame {
                                                code: 1002,
                                                reason: "Unsupported protocol version".into(),
                                            })))
                                            .await;
                                        break;
                                    }
                                    if next_role != session.role {
                                        state.unregister_role(session.role);
                                        state.register_role(next_role);
                                        session.role = next_role;
                                    }
                                    session.player_handle = next_handle
                                        .map(|h| h.trim().to_string())
                                        .filter(|h| !h.is_empty());

                                    let updated = state
                                        .handle_client_hello(
                                            session.role,
                                            session.player_handle.as_deref(),
                                            next_settlement.as_deref(),
                                            next_epoch,
                                        )
                                        .await;
                                    session.settlement_id = updated.resolved_settlement_id;
                                    if !send_binary_frame(&mut sender, &updated.welcome).await {
                                        break;
                                    }
                                    if let Some(sky) = updated.initial_sky {
                                        if !send_binary_frame(&mut sender, &ServerFrame::SkyObservation(sky)).await {
                                            break;
                                        }
                                    }
                                }
                                Err(err) => {
                                    warn!(error = %err, "Failed to decode inbound binary ClientFrame");
                                }
                            }
                        }
                        Some(Ok(Message::Ping(payload))) => {
                            if sender.send(Message::Pong(payload)).await.is_err() {
                                break;
                            }
                        }
                        Some(Ok(Message::Pong(_))) => {}
                        Some(Ok(Message::Text(_))) => {
                            warn!("Ignored non-binary WebSocket Text frame on binary /ws channel");
                        }
                        Some(Ok(Message::Close(_))) | Some(Err(_)) | None => {
                            break;
                        }
                    }
                }
            }
        }
    }

    // Cleanup on disconnect: decrement role counter and fold offline operators into vaults.
    state.unregister_role(session.role);
    if session.role == ClientRole::SettlementOperator {
        if let Some(handle) = session.player_handle.as_deref() {
            state
                .handle_operator_disconnect(handle, &session.settlement_id)
                .await;
        }
    }
    info!(
        role = ?session.role,
        settlement_id = %session.settlement_id,
        "Binary WebSocket client disconnected"
    );
}

#[allow(clippy::type_complexity)]
async fn read_initial_hello(
    sender: &mut futures_util::stream::SplitSink<WebSocket, Message>,
    receiver: &mut futures_util::stream::SplitStream<WebSocket>,
) -> Option<(u16, ClientRole, Option<String>, Option<String>, Option<u64>)> {
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Binary(bytes)) => match decode_client_frame(&bytes) {
                Ok(ClientFrame::ClientHello {
                    protocol_version,
                    role,
                    player_handle,
                    settlement_id,
                    last_known_epoch_id,
                }) => {
                    return Some((
                        protocol_version,
                        role,
                        player_handle,
                        settlement_id,
                        last_known_epoch_id,
                    ));
                }
                Ok(_) => {
                    let _ = sender
                        .send(Message::Close(Some(CloseFrame {
                            code: 1002,
                            reason: "First WebSocket frame must be CLIENT_HELLO".into(),
                        })))
                        .await;
                    return None;
                }
                Err(err) => {
                    warn!(error = %err, "Malformed binary ClientHello frame");
                    let _ = sender
                        .send(Message::Close(Some(CloseFrame {
                            code: 1002,
                            reason: "Malformed MessagePack CLIENT_HELLO frame".into(),
                        })))
                        .await;
                    return None;
                }
            },
            Ok(Message::Ping(payload)) => {
                if sender.send(Message::Pong(payload)).await.is_err() {
                    return None;
                }
            }
            Ok(Message::Pong(_)) => {}
            Ok(Message::Text(_)) => {
                let _ = sender
                    .send(Message::Close(Some(CloseFrame {
                        code: 1003,
                        reason: "Binary MessagePack frames required on /ws".into(),
                    })))
                    .await;
                return None;
            }
            Ok(Message::Close(_)) | Err(_) => return None,
        }
    }
    None
}

async fn handle_static_root(State(state): State<Arc<AppState>>) -> Response {
    if let Some(dir) = state.static_dir() {
        let index_path = dir.join("index.html");
        if let Ok(bytes) = tokio::fs::read(&index_path).await {
            return build_static_response(bytes, &index_path);
        }
    }
    Html(EMBEDDED_FALLBACK_HTML).into_response()
}

async fn handle_static_path(
    State(state): State<Arc<AppState>>,
    AxumPath(req_path): AxumPath<String>,
) -> Response {
    if req_path.starts_with("api/")
        || req_path == "api"
        || req_path.starts_with("updates/")
        || req_path == "updates"
        || req_path == "ws"
    {
        return StatusCode::NOT_FOUND.into_response();
    }

    let Some(base_dir) = state.static_dir() else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let Some(candidate) = resolve_safe_static_path(base_dir, &req_path) else {
        return StatusCode::BAD_REQUEST.into_response();
    };

    if candidate.is_file() {
        if let Ok(bytes) = tokio::fs::read(&candidate).await {
            return build_static_response(bytes, &candidate);
        }
    }

    // SPA fallback for extensionless client routes.
    if !req_path.contains('.') {
        let index_path = base_dir.join("index.html");
        if let Ok(bytes) = tokio::fs::read(&index_path).await {
            return build_static_response(bytes, &index_path);
        }
    }

    StatusCode::NOT_FOUND.into_response()
}

fn resolve_safe_static_path(base_dir: &Path, req_path: &str) -> Option<PathBuf> {
    if req_path.contains('\0') {
        return None;
    }
    let rel = Path::new(req_path.trim_start_matches('/'));
    let mut clean = PathBuf::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }

    let joined = base_dir.join(clean);
    if !joined.exists() {
        return Some(joined);
    }

    let canon_base = std::fs::canonicalize(base_dir).ok()?;
    let canon_target = std::fs::canonicalize(&joined).ok()?;
    if canon_target.starts_with(&canon_base) {
        Some(canon_target)
    } else {
        None
    }
}

fn build_static_response(bytes: Vec<u8>, path: &Path) -> Response {
    let mime = mime_type_for_path(path);
    let mut resp = (StatusCode::OK, bytes).into_response();
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    resp
}

fn mime_type_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("wasm") => "application/wasm",
        Some("json") => "application/json; charset=utf-8",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("ico") => "image/x-icon",
        Some("wgsl") | Some("txt") => "text/plain; charset=utf-8",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Embedded zero-emoji hard-sci-fi fallback HTML status console served at `GET /`
/// whenever compiled `client-observatory/dist` assets are not present on disk.
const EMBEDDED_FALLBACK_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>CIVILIZATION NO. 192 // OBSERVATORY TELEMETRY CONSOLE</title>
  <style>
    :root {
      color-scheme: dark;
      --bg: #080b10;
      --panel: #10151e;
      --border: #253042;
      --fg: #d7e0ec;
      --muted: #7f8fa6;
      --accent: #c9a25e;
      --mono: "IBM Plex Mono", "JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      padding: 32px 24px;
      background: var(--bg);
      color: var(--fg);
      font-family: var(--mono);
      line-height: 1.55;
    }
    main { max-width: 920px; margin: 0 auto; }
    header {
      border-bottom: 1px solid var(--border);
      padding-bottom: 16px;
      margin-bottom: 24px;
    }
    h1 {
      margin: 0 0 6px;
      font-size: 1.15rem;
      letter-spacing: 0.14em;
      font-weight: 600;
      color: var(--accent);
    }
    .subtitle { color: var(--muted); font-size: 0.85rem; margin: 0; }
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
      gap: 16px;
      margin-bottom: 24px;
    }
    section {
      background: var(--panel);
      border: 1px solid var(--border);
      padding: 16px;
    }
    h2 {
      margin: 0 0 12px;
      font-size: 0.78rem;
      letter-spacing: 0.12em;
      text-transform: uppercase;
      color: var(--muted);
    }
    dl { margin: 0; display: grid; grid-template-columns: auto 1fr; gap: 6px 14px; font-size: 0.84rem; }
    dt { color: var(--muted); }
    dd { margin: 0; text-align: right; color: var(--fg); }
    ul { margin: 0; padding-left: 18px; font-size: 0.84rem; }
    li { margin-bottom: 6px; }
    code { color: var(--accent); }
    footer { color: var(--muted); font-size: 0.76rem; border-top: 1px solid var(--border); padding-top: 14px; }
  </style>
</head>
<body>
  <main>
    <header>
      <h1>CIVILIZATION NO. 192 // AUTHORITATIVE GATEWAY</h1>
      <p class="subtitle">Single-Port HTTP + Binary WebSocket Telemetry Node (Fallback Console — build client-observatory/dist for WebGPU dome)</p>
    </header>
    <div class="grid">
      <section>
        <h2>Universe Telemetry</h2>
        <dl id="status-list">
          <dt>Civilization</dt><dd id="st-civ">--</dd>
          <dt>Season / Epoch</dt><dd id="st-epoch">--</dd>
          <dt>Era</dt><dd id="st-era">--</dd>
          <dt>Catastrophe</dt><dd id="st-cat">--</dd>
          <dt>Surface Temp</dt><dd id="st-temp">--</dd>
          <dt>Radiative Flux</dt><dd id="st-flux">--</dd>
          <dt>Time Compression</dt><dd id="st-tc">--</dd>
          <dt>Online Clients</dt><dd id="st-online">--</dd>
        </dl>
      </section>
      <section>
        <h2>Endpoints &amp; Compatibility</h2>
        <ul>
          <li><code>GET /api/status</code> — Epoch and continental state</li>
          <li><code>GET /api/chronicle</code> — Historical chronicles and monolith strata</li>
          <li><code>GET /api/version</code> — Client compatibility and release manifest</li>
          <li><code>GET /ws</code> — Binary MessagePack stream (15s keepalive)</li>
        </ul>
        <dl style="margin-top:12px;">
          <dt>Server Version</dt><dd id="ver-server">--</dd>
          <dt>Wire Protocol</dt><dd id="ver-proto">--</dd>
        </dl>
      </section>
    </div>
    <footer>
      Fog of Astrophysics Active: 512-bit 4-body phase-space vectors remain strictly isolated inside civ192-server memory.
    </footer>
  </main>
  <script>
    async function refresh() {
      try {
        const [stRes, verRes] = await Promise.all([
          fetch('/api/status', { cache: 'no-store' }),
          fetch('/api/version', { cache: 'no-store' })
        ]);
        if (stRes.ok) {
          const s = await stRes.json();
          document.getElementById('st-civ').textContent = s.current_civ_label || s.civ_label || '--';
          document.getElementById('st-epoch').textContent = 'S' + s.season_id + ' / E' + s.epoch_id;
          document.getElementById('st-era').textContent = s.era;
          document.getElementById('st-cat').textContent = s.active_catastrophe;
          document.getElementById('st-temp').textContent = Number(s.surface_temp_kelvin).toFixed(1) + ' K';
          document.getElementById('st-flux').textContent = Number(s.surface_radiative_flux_wm2).toFixed(1) + ' W/m2';
          document.getElementById('st-tc').textContent = Number(s.time_compression_factor).toFixed(1) + 'x';
          document.getElementById('st-online').textContent = s.operators_online + ' op / ' + s.watchers_online + ' watch';
        }
        if (verRes.ok) {
          const v = await verRes.json();
          document.getElementById('ver-server').textContent = 'v' + v.server_version;
          document.getElementById('ver-proto').textContent = 'v' + v.protocol_version;
        }
      } catch (_) {}
    }
    refresh();
    setInterval(refresh, 2000);
  </script>
</body>
</html>
"#;
