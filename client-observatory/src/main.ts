import {
  type ApiChronicleResponse,
  type ApiStatusResponse,
  fetchServerChronicle,
  fetchServerStatus,
} from './chronicle/apiClient.ts';
import {
  escapeHtml,
  formatAngularDiameter,
  formatAzimuth,
  formatCatastrophe,
  formatCivLabel,
  formatElevation,
  formatEraLabel,
  formatFlux,
  formatGravityMag,
  formatOmega,
  formatPopulation,
  formatProgressionLevel,
  formatSnowPhase,
  formatTemp,
  formatTimeCompression,
} from './chronicle/formatters.ts';
import {
  type ClientRole,
  type CommandPayload,
  type EpochEventNotice,
  type GameProgressionLevel,
  type ServerFrame,
  type SettlementStateSnapshot,
  type SkyObservationSnapshot,
  buildOfflinePreviewSnapshot,
  buildQin1FullAdderPreset,
  buildQin1HalfAdderPreset,
} from './net/protocol.ts';
import { type ConnectionState, ObservatoryWsClient } from './net/wsClient.ts';
import { Qin1Workbench } from './qin1/workbench.ts';
import './styles.css';
import { CelestialSkyRenderer, type RendererStatus } from './webgpu/skyRenderer.ts';

interface AckLogLine {
  timestamp: string;
  accepted: boolean;
  text: string;
}

interface AppState {
  role: ClientRole;
  serverAssignedRole: ClientRole;
  connState: ConnectionState;
  connDetail: string;
  rttMs: number | null;
  seasonId: number;
  epochId: number;
  civLabel: string;
  progressionLevel: GameProgressionLevel;
  liveStreamReceived: boolean;
  sky: SkyObservationSnapshot;
  settlements: SettlementStateSnapshot[];
  events: EpochEventNotice[];
  apiStatus: ApiStatusResponse | null;
  apiChronicle: ApiChronicleResponse | null;
  archiveTab: 'CHRONICLE' | 'MONOLITHS' | 'EVENTS';
  archiveQuery: string;
  selectedSettlement: string;
  dehydrateRatio: number;
  bitA: 0 | 1;
  bitB: 0 | 1;
  carryIn: 0 | 1;
  ackLog: AckLogLine[];
  rendererStatus: RendererStatus;
}

const DEFAULT_SETTLEMENTS = ['east-basin', 'west-rift', 'polar-abyss'];

const state: AppState = {
  role: 'OBSERVATORY_WATCHER',
  serverAssignedRole: 'OBSERVATORY_WATCHER',
  connState: 'CONNECTING',
  connDetail: 'Initializing link',
  rttMs: null,
  seasonId: 1,
  epochId: 0,
  civLabel: 'Civ #000',
  progressionLevel: 'LEVEL1_COSMIC_STRUCTURE',
  liveStreamReceived: false,
  sky: buildOfflinePreviewSnapshot(0),
  settlements: [],
  events: [],
  apiStatus: null,
  apiChronicle: null,
  archiveTab: 'CHRONICLE',
  archiveQuery: '',
  selectedSettlement: 'east-basin',
  dehydrateRatio: 0.4,
  bitA: 1,
  bitB: 1,
  carryIn: 0,
  ackLog: [],
  rendererStatus: { mode: 'ASTROLABE_2D', reason: 'Initializing renderer' },
};

function nowStamp(): string {
  const d = new Date();
  return d.toTimeString().slice(0, 8);
}

function pushAck(accepted: boolean, text: string): void {
  state.ackLog.unshift({ timestamp: nowStamp(), accepted, text });
  if (state.ackLog.length > 24) {
    state.ackLog.pop();
  }
  renderAckLog();
}

function mountShell(root: HTMLElement): void {
  root.innerHTML = `
    <div class="shell">
      <header class="topbar">
        <div class="brand-block">
          <span class="brand-code">CIV-192</span>
          <span class="brand-sep">//</span>
          <span class="brand-title">Watchman Observatory Terminal</span>
        </div>
        <div class="status-strip">
          <span id="badge-civ" class="badge badge-brass">Civ #000</span>
          <span id="badge-level" class="badge">LEVEL 1</span>
          <span id="badge-era" class="badge badge-stable">STABLE ERA</span>
          <span id="badge-catastrophe" class="badge">NOMINAL</span>
          <span id="badge-exit" class="badge" style="display:none">EXIT</span>
          <span id="badge-hourglass" class="badge">1.0x REALTIME</span>
          <span id="badge-conn" class="badge">
            <span id="conn-dot" class="dot"></span>
            <span id="conn-label">CONNECTING</span>
            <span id="conn-rtt" class="tag-muted">-- ms</span>
          </span>
          <div class="role-toggle" role="group" aria-label="Client role">
            <button id="role-watcher" class="role-btn active" type="button">OBSERVATORY_WATCHER</button>
            <button id="role-operator" class="role-btn" type="button">SETTLEMENT_OPERATOR</button>
          </div>
        </div>
      </header>

      <main class="main-grid">
        <section class="panel">
          <div class="panel-header">
            <span class="panel-title">01 // Celestial Dome Projection</span>
            <span id="dome-stream-label" class="panel-meta">PREVIEW ORBIT</span>
          </div>
          <div class="dome-stage">
            <canvas id="sky-canvas" class="dome-canvas"></canvas>
            <div class="dome-hud-tl">
              <span id="hud-backend" class="hud-pill hud-pill-brass">MODE: INITIALIZING</span>
              <span id="hud-coords" class="hud-pill">EAST-BASIN // 34.3N 108.9E</span>
            </div>
            <div class="dome-hud-tr">
              <span id="hud-moon" class="hud-pill">GIANT MOON: ABSENT</span>
              <span id="hud-snow" class="hud-pill">CLEAR ATMOSPHERE</span>
            </div>
            <div class="dome-hud-bl">
              <span id="hud-year" class="hud-pill">T+0.000 YR</span>
            </div>
            <div class="dome-hud-br">
              <span id="hud-omen" class="hud-pill" style="display:none">STATIONARY OMEN</span>
            </div>
          </div>
          <div class="dome-footer">
            <span id="renderer-reason">Probing Secure Context and WebGPU adapter...</span>
            <span>FOG OF ASTROPHYSICS: SURFACE PROJECTION ONLY</span>
          </div>
        </section>

        <div class="telemetry-stack">
          <section class="panel">
            <div class="panel-header">
              <span class="panel-title">02 // Celestial Telemetry Matrix</span>
              <span id="tick-label" class="panel-meta">EPOCH 0 // TICK 0</span>
            </div>
            <div class="panel-body">
              <div class="kpi-grid">
                <div class="kpi-cell">
                  <span class="kpi-label">Radiative Flux</span>
                  <span id="kpi-flux" class="kpi-value">1361.0 W/m^2</span>
                  <span class="kpi-sub">surface irradiance</span>
                </div>
                <div class="kpi-cell">
                  <span class="kpi-label">Surface Temp</span>
                  <span id="kpi-temp-k" class="kpi-value">288.2 K</span>
                  <span id="kpi-temp-c" class="kpi-sub">+15.0 deg C</span>
                </div>
                <div class="kpi-cell">
                  <span class="kpi-label">Effective Gravity</span>
                  <span id="kpi-grav" class="kpi-value">9.810 m/s^2</span>
                  <span id="kpi-grav-vec" class="kpi-sub">[0.00, 0.00, -9.81]</span>
                </div>
                <div class="kpi-cell">
                  <span class="kpi-label">Snow Regime</span>
                  <span id="kpi-snow" class="kpi-value" style="font-size:11px">CLEAR</span>
                  <span id="kpi-watchers" class="kpi-sub">watchers: --</span>
                </div>
              </div>

              <div id="conservation-bar" class="conservation-bar">
                <span>CONSERVATION CHECK: VISIBLE SUNS + FLYING STARS = 3</span>
                <span id="conservation-val" class="conservation-ok">1 + 2 = 3 [PASS]</span>
              </div>

              <div class="table-wrap">
                <table class="tech-table">
                  <thead>
                    <tr>
                      <th>Body</th>
                      <th>Azimuth</th>
                      <th>Elevation</th>
                      <th>Ang. Diam</th>
                      <th>Mag</th>
                      <th>Polarization</th>
                      <th>Omega_t (rad/s)</th>
                      <th>State</th>
                    </tr>
                  </thead>
                  <tbody id="stars-tbody"></tbody>
                </table>
              </div>
            </div>
          </section>

          <section class="panel">
            <div class="panel-header">
              <span class="panel-title">03 // Continental Settlements</span>
              <span id="settlement-count" class="panel-meta">0 ACTIVE</span>
            </div>
            <div class="panel-body">
              <div class="table-wrap">
                <table class="tech-table">
                  <thead>
                    <tr>
                      <th>Settlement</th>
                      <th>Civ</th>
                      <th>Awake Pop</th>
                      <th>Dry Rolls / Cap</th>
                      <th>Water</th>
                      <th>Food</th>
                      <th>Fire Risk</th>
                      <th>Temp</th>
                      <th>Status</th>
                    </tr>
                  </thead>
                  <tbody id="settlements-tbody"></tbody>
                </table>
              </div>
            </div>
          </section>
        </div>
      </main>

      <section class="bottom-grid">
        <article class="panel">
          <div class="panel-header">
            <span class="panel-title">04 // Deep-Crust Monolith &amp; Chronicle Archive</span>
            <div class="tab-bar">
              <button id="tab-chronicle" class="tab-btn active" type="button">CHRONICLE</button>
              <button id="tab-monoliths" class="tab-btn" type="button">MONOLITHS</button>
              <button id="tab-events" class="tab-btn" type="button">LIVE EVENTS</button>
              <button id="btn-refresh-archive" class="btn" type="button">REFRESH</button>
            </div>
          </div>
          <div class="panel-body">
            <div class="archive-toolbar">
              <input
                id="archive-search"
                class="input"
                type="search"
                placeholder="Filter by Civ #, catastrophe, monolith title, or inscription..."
              />
            </div>
            <div id="archive-list" class="archive-list"></div>
          </div>
        </article>

        <article class="panel">
          <div class="panel-header">
            <span class="panel-title">05 // Operator Decree &amp; Qin-1 Circuit Terminal</span>
            <span id="operator-status-label" class="panel-meta">READ-ONLY</span>
          </div>
          <div class="panel-body">
            <div id="observer-banner" class="observer-notice">
              <span>Role is OBSERVATORY_WATCHER (read-only). Switch to SETTLEMENT_OPERATOR to submit decrees.</span>
              <button id="btn-switch-operator" class="btn btn-brass" type="button">ELEVATE</button>
            </div>

            <div class="decree-grid" style="margin-top:10px">
              <div class="row">
                <label class="kpi-label" for="sel-settlement" style="min-width:90px">Target Site</label>
                <select id="sel-settlement" class="select row-grow">
                  <option value="east-basin">east-basin</option>
                  <option value="west-rift">west-rift</option>
                  <option value="polar-abyss">polar-abyss</option>
                </select>
              </div>

              <div class="decree-card">
                <div class="decree-card-title">
                  <span>PHYSIOLOGICAL DECREES</span>
                  <span class="tabular" id="dehydrate-pct">40%</span>
                </div>
                <div class="row">
                  <input id="range-dehydrate" class="slider row-grow" type="range" min="10" max="100" step="5" value="40" />
                  <button id="btn-dehydrate" class="btn btn-brass" type="button">DEHYDRATE</button>
                  <button id="btn-rehydrate" class="btn" type="button">REHYDRATE</button>
                </div>
              </div>

              <div class="decree-card">
                <div class="decree-card-title">
                  <span>ENGRAVE DEEP-CRUST MONOLITH</span>
                  <span>CROSS-EPOCH HERITAGE</span>
                </div>
                <div class="row">
                  <input id="monolith-title" class="input row-grow" type="text" placeholder="Stele title (e.g. Polar Star Alert)" maxlength="80" />
                  <select id="monolith-stratum" class="select" style="width:128px">
                    <option value="1">Stratum T1</option>
                    <option value="2">Stratum T2</option>
                    <option value="3">Stratum T3</option>
                  </select>
                </div>
                <textarea id="monolith-body" class="textarea" placeholder="Engrave calendar notes, orbital warnings, or civilization epitaph..."></textarea>
                <div class="row" style="justify-content:flex-end">
                  <button id="btn-engrave" class="btn btn-brass" type="button">ENGRAVE_MONOLITH</button>
                </div>
              </div>

              <div class="decree-card">
                <div class="decree-card-title">
                  <span>QIN-1 FLAG COMPUTER PRESETS</span>
                  <span>WHITE=0 // BLACK=1</span>
                </div>
                <div class="row">
                  <span class="kpi-label">A</span>
                  <button id="bit-a" class="bit-toggle bit-on" type="button">1</button>
                  <span class="kpi-label">B</span>
                  <button id="bit-b" class="bit-toggle bit-on" type="button">1</button>
                  <span class="kpi-label">C_in</span>
                  <button id="bit-c" class="bit-toggle" type="button">0</button>
                  <button id="btn-half-adder" class="btn btn-brass row-grow" type="button">COMMIT HALF-ADDER (6)</button>
                  <button id="btn-full-adder" class="btn btn-brass row-grow" type="button">COMMIT FULL-ADDER (15)</button>
                </div>
              </div>

              <div class="ack-console" id="ack-console" aria-live="polite"></div>
            </div>
          </div>
        </article>
      </section>

      <section class="panel" id="qin1-workbench-panel"></section>

      <footer class="footer-note">
        <span>PROJECT CIV-192 // SINGLE-PORT MULTIPLEXED HTTP + BINARY MSGPACK WEBSOCKET (/ws) // 15s HEARTBEAT</span>
        <span id="season-footer">SEASON 1 // ARCHIVED SEASONS: 0</span>
      </footer>
    </div>
  `;
}

function el<T extends HTMLElement>(id: string): T {
  const node = document.getElementById(id);
  if (!node) throw new Error(`Missing DOM element #${id}`);
  return node as T;
}

function renderTopBar(): void {
  el('badge-civ').textContent = state.civLabel;
  el('badge-level').textContent = formatProgressionLevel(state.progressionLevel);

  const eraEl = el('badge-era');
  eraEl.textContent = formatEraLabel(state.sky.era);
  eraEl.className = `badge ${state.sky.era === 'STABLE_ERA' ? 'badge-stable' : 'badge-chaotic'}`;

  const catEl = el('badge-catastrophe');
  catEl.textContent = formatCatastrophe(state.sky.active_catastrophe);
  catEl.className = `badge ${state.sky.active_catastrophe === 'NONE' ? '' : 'badge-alert'}`;

  const exitEl = el('badge-exit');
  if (state.sky.exit_portal_active) {
    exitEl.style.display = 'inline-flex';
    exitEl.className = 'badge badge-exit-active';
  } else {
    exitEl.style.display = 'none';
  }

  el('badge-hourglass').textContent = formatTimeCompression(state.sky.time_compression_factor);

  const dot = el('conn-dot');
  dot.className = 'dot';
  if (state.connState === 'CONNECTED') dot.classList.add('dot-connected');
  else if (state.connState === 'RECONNECTING' || state.connState === 'CONNECTING') {
    dot.classList.add('dot-reconnecting');
  } else {
    dot.classList.add('dot-offline');
  }

  el('conn-label').textContent = state.connState;
  el('conn-rtt').textContent = state.rttMs !== null ? `${state.rttMs} ms` : '-- ms';

  const isOp = state.role === 'SETTLEMENT_OPERATOR';
  el('role-watcher').classList.toggle('active', !isOp);
  el('role-operator').classList.toggle('active', isOp);

  el('observer-banner').style.display = isOp ? 'none' : 'flex';
  el('operator-status-label').textContent = isOp ? 'OPERATOR ARMED' : 'READ-ONLY';

  const disableDecrees = !isOp || state.connState !== 'CONNECTED';
  el<HTMLButtonElement>('btn-dehydrate').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-rehydrate').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-engrave').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-half-adder').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-full-adder').disabled = disableDecrees;
}

function renderDomeHud(): void {
  const s = state.sky;
  el('dome-stream-label').textContent = state.liveStreamReceived
    ? `LIVE /ws // ${s.settlement_id.toUpperCase()}`
    : 'OFFLINE PREVIEW ORBIT';

  el('hud-backend').textContent =
    state.rendererStatus.mode === 'WEBGPU' ? 'MODE: WEBGPU WGSL' : 'MODE: ASTROLABE 2D';
  el('renderer-reason').textContent = state.rendererStatus.reason;

  const latDir = s.observer_lat_deg >= 0 ? 'N' : 'S';
  const lonDir = s.observer_lon_deg >= 0 ? 'E' : 'W';
  el('hud-coords').textContent = `${s.settlement_id.toUpperCase()} // ${Math.abs(s.observer_lat_deg).toFixed(1)}${latDir} ${Math.abs(s.observer_lon_deg).toFixed(1)}${lonDir}`;

  const moonEl = el('hud-moon');
  moonEl.textContent = s.giant_moon_present ? 'GIANT MOON: VISIBLE (1/4 SKY)' : 'GIANT MOON: ABSENT';
  moonEl.className = s.giant_moon_present ? 'hud-pill hud-pill-brass' : 'hud-pill';

  const snowEl = el('hud-snow');
  snowEl.textContent = formatSnowPhase(s.snow_phase);
  snowEl.className = s.snow_phase !== 'NONE' ? 'hud-pill hud-pill-warn' : 'hud-pill';

  el('hud-year').textContent = `T+${s.sim_time_years.toFixed(3)} YR`;

  const hasOmen = s.stars.some((st) => st.stationary_omen);
  const omenEl = el('hud-omen');
  if (hasOmen) {
    omenEl.style.display = 'inline-block';
    omenEl.className = 'hud-pill hud-pill-warn';
    omenEl.textContent = 'ALERT: STATIONARY OMEN (OMEGA_T -> 0)';
  } else {
    omenEl.style.display = 'none';
  }
}

function renderTelemetryMatrix(): void {
  const s = state.sky;
  el('tick-label').textContent = `EPOCH ${s.epoch_id} // TICK ${s.server_tick}`;
  el('kpi-flux').textContent = formatFlux(s.surface_radiative_flux_wm2);

  const temp = formatTemp(s.surface_temp_kelvin);
  el('kpi-temp-k').textContent = temp.k;
  el('kpi-temp-c').textContent = temp.c;

  el('kpi-grav').textContent = formatGravityMag(s.effective_gravity_vec);
  el('kpi-grav-vec').textContent = `[${s.effective_gravity_vec.map((n) => n.toFixed(2)).join(', ')}]`;

  const snowShort =
    s.snow_phase === 'NONE'
      ? 'CLEAR'
      : s.snow_phase === 'WATER_SNOW'
        ? 'STAGE 1 H2O'
        : s.snow_phase === 'DRY_ICE_SNOW'
          ? 'STAGE 2 CO2'
          : 'STAGE 3 O2/N2';
  el('kpi-snow').textContent = snowShort;
  el('kpi-watchers').textContent = `watchers: ${state.apiStatus?.watchers_online ?? '--'}`;

  let suns = 0;
  let flying = 0;
  for (const star of s.stars) {
    if (star.polarization_state === 'SOLAR_CORONA') suns += 1;
    else flying += 1;
  }
  const total = suns + flying;
  const consEl = el('conservation-val');
  consEl.textContent = `${suns} + ${flying} = ${total} [${total === 3 ? 'PASS' : 'CHECK'}]`;
  consEl.className = total === 3 ? 'conservation-ok' : 'conservation-warn';

  el('stars-tbody').innerHTML = s.stars
    .map((st) => {
      const polClass = st.polarization_state === 'SOLAR_CORONA' ? 'tag-solar' : 'tag-flying';
      const flags: string[] = [];
      if (st.elevation_rad < 0) flags.push('BELOW');
      if (st.eclipsed) flags.push('ECLIPSED');
      if (st.stationary_omen) flags.push('OMEN');
      const flagText = flags.length ? flags.join(' / ') : 'CLEAR';
      return `
        <tr class="${st.stationary_omen ? 'row-omen' : ''}">
          <td>STAR-${st.star_index}</td>
          <td>${formatAzimuth(st.azimuth_rad)}</td>
          <td>${formatElevation(st.elevation_rad)}</td>
          <td>${formatAngularDiameter(st.angular_diameter_rad)}</td>
          <td>${st.apparent_magnitude.toFixed(2)}</td>
          <td class="${polClass}">${st.polarization_state}</td>
          <td>${formatOmega(st.transverse_angular_vel)}</td>
          <td class="${st.stationary_omen ? 'tag-omen' : 'tag-muted'}">${flagText}</td>
        </tr>
      `;
    })
    .join('');
}

function renderSettlements(): void {
  const list = state.settlements;
  el('settlement-count').textContent = `${list.filter((s) => s.alive).length} / ${list.length || 0} ALIVE`;

  if (list.length === 0) {
    el('settlements-tbody').innerHTML = `
      <tr>
        <td colspan="9" class="tag-muted" style="text-align:center;padding:12px">
          Awaiting authoritative SETTLEMENT_UPDATE frames from /ws...
        </td>
      </tr>
    `;
    return;
  }

  // Keep settlement dropdown synced with authoritative IDs
  const sel = el<HTMLSelectElement>('sel-settlement');
  const existingVals = new Set(Array.from(sel.options).map((o) => o.value));
  for (const s of list) {
    if (!existingVals.has(s.settlement_id)) {
      const opt = document.createElement('option');
      opt.value = s.settlement_id;
      opt.textContent = s.settlement_id;
      sel.appendChild(opt);
      existingVals.add(s.settlement_id);
    }
  }

  el('settlements-tbody').innerHTML = list
    .map((s) => {
      const t = formatTemp(s.surface_temp_kelvin);
      return `
        <tr>
          <td>${escapeHtml(s.settlement_id)}</td>
          <td>${escapeHtml(s.civ_label || formatCivLabel(s.civ_number))}</td>
          <td>${formatPopulation(s.awake_population)}</td>
          <td>${formatPopulation(s.dehydrated_rolls)} / ${formatPopulation(s.vault_capacity)}</td>
          <td>${s.water_reserves.toFixed(1)}</td>
          <td>${s.food_reserves.toFixed(1)}</td>
          <td class="${s.vault_fire_risk > 0.5 ? 'tag-omen' : 'tag-muted'}">${(s.vault_fire_risk * 100).toFixed(0)}%</td>
          <td>${t.k}</td>
          <td class="${s.alive ? 'tag-alive' : 'tag-dead'}">${s.alive ? 'ALIVE' : 'WIPED'}</td>
        </tr>
      `;
    })
    .join('');
}

function renderArchive(): void {
  el('tab-chronicle').classList.toggle('active', state.archiveTab === 'CHRONICLE');
  el('tab-monoliths').classList.toggle('active', state.archiveTab === 'MONOLITHS');
  el('tab-events').classList.toggle('active', state.archiveTab === 'EVENTS');

  const q = state.archiveQuery.trim().toLowerCase();
  const container = el('archive-list');

  if (state.archiveTab === 'CHRONICLE') {
    const entries = (state.apiChronicle?.chronicles ?? []).filter((c) => {
      if (!q) return true;
      return `${c.civ_label} ${c.outcome} ${c.catastrophe} ${c.peak_tech_stage} ${c.summary}`
        .toLowerCase()
        .includes(q);
    });
    if (entries.length === 0) {
      container.innerHTML = `<div class="empty-state">No chronicle entries match current filter.</div>`;
      return;
    }
    container.innerHTML = entries
      .map(
        (c) => `
          <div class="archive-item">
            <div class="archive-item-head">
              <span class="tag-solar">${escapeHtml(c.civ_label)} // ${escapeHtml(c.outcome)}</span>
              <span class="tag-muted">${escapeHtml(c.catastrophe)} // ${c.sim_time_years.toFixed(2)} YR</span>
            </div>
            <div class="archive-item-body">${escapeHtml(c.summary || `Stage: ${c.peak_tech_stage}`)}</div>
          </div>
        `,
      )
      .join('');
  } else if (state.archiveTab === 'MONOLITHS') {
    const monoliths = (state.apiChronicle?.monoliths ?? []).filter((m) => {
      if (!q) return true;
      return `${m.civ_label} ${m.title} ${m.inscription} ${m.settlement_id}`
        .toLowerCase()
        .includes(q);
    });
    if (monoliths.length === 0) {
      container.innerHTML = `<div class="empty-state">No deep-crust monolith inscriptions recovered yet.</div>`;
      return;
    }
    container.innerHTML = monoliths
      .map(
        (m) => `
          <div class="archive-item">
            <div class="archive-item-head">
              <span class="archive-item-title">${escapeHtml(m.title)}</span>
              <span class="tag-solar">${escapeHtml(m.civ_label)} // T${m.stratum_tier}</span>
            </div>
            <div class="archive-item-body">${escapeHtml(m.inscription)}</div>
            <div class="archive-item-head">
              <span class="tag-muted">${escapeHtml(m.settlement_id)} (${m.coords_lat_deg.toFixed(1)}, ${m.coords_lon_deg.toFixed(1)})</span>
              <span class="tag-muted">weathering ${(m.weathering * 100).toFixed(0)}%</span>
            </div>
          </div>
        `,
      )
      .join('');
  } else {
    const evs = state.events.filter((ev) => {
      if (!q) return true;
      return `${ev.event_code} ${ev.headline} ${ev.detail} ${ev.civ_number}`
        .toLowerCase()
        .includes(q);
    });
    if (evs.length === 0) {
      container.innerHTML = `<div class="empty-state">No live EPOCH_EVENT broadcasts received in this session.</div>`;
      return;
    }
    container.innerHTML = evs
      .map(
        (ev) => `
          <div class="archive-item">
            <div class="archive-item-head">
              <span class="tag-omen">${escapeHtml(formatCivLabel(ev.civ_number))} // ${escapeHtml(ev.event_code)}</span>
              <span class="tag-muted">T+${ev.sim_time_years.toFixed(2)} YR</span>
            </div>
            <div class="archive-item-title">${escapeHtml(ev.headline)}</div>
            <div class="archive-item-body">${escapeHtml(ev.detail)}</div>
          </div>
        `,
      )
      .join('');
  }

  el('season-footer').textContent = `SEASON ${state.apiChronicle?.season_id ?? state.seasonId} // ARCHIVED SEASONS: ${state.apiChronicle?.archived_seasons ?? 0}`;
}

function renderAckLog(): void {
  const box = el('ack-console');
  if (state.ackLog.length === 0) {
    box.innerHTML = `<span class="tag-muted">[READY] Awaiting command telemetry...</span>`;
    return;
  }
  box.innerHTML = state.ackLog
    .map(
      (line) =>
        `<div class="${line.accepted ? 'ack-ok' : 'ack-err'}">[${line.timestamp}] ${escapeHtml(line.text)}</div>`,
    )
    .join('');
}

async function refreshHttpArchives(reason: string): Promise<void> {
  const [status, chronicle] = await Promise.all([fetchServerStatus(), fetchServerChronicle()]);
  if (status) {
    state.apiStatus = status;
    if (!state.liveStreamReceived) {
      state.seasonId = status.season_id;
      state.epochId = status.epoch_id;
      state.civLabel = status.civ_label;
    }
  }
  if (chronicle) {
    state.apiChronicle = chronicle;
  }
  renderTelemetryMatrix();
  renderArchive();
  if (status || chronicle) {
    pushAck(true, `Archive synced (${reason})`);
  }
}

let workbenchRef: Qin1Workbench | null = null;
let pendingElevatedCircuit: Extract<CommandPayload, { cmd: 'COMMIT_CIRCUIT' }> | null = null;
let pendingElevationTimer: number | null = null;
let wsRef: ObservatoryWsClient | null = null;

function clearPendingElevation(): void {
  pendingElevatedCircuit = null;
  if (pendingElevationTimer !== null) {
    window.clearTimeout(pendingElevationTimer);
    pendingElevationTimer = null;
  }
}

function handleServerFrame(frame: ServerFrame): void {
  switch (frame.type) {
    case 'SERVER_WELCOME':
      state.seasonId = frame.season_id;
      state.epochId = frame.epoch_id;
      state.civLabel = frame.current_civ_label;
      state.progressionLevel = frame.progression_level;
      state.serverAssignedRole = frame.assigned_role;
      state.sky.giant_moon_present = frame.giant_moon_present;
      pushAck(true, `WELCOME ${frame.current_civ_label} (${frame.assigned_role})`);
      if (frame.wakeup_chronicle_log) {
        pushAck(true, `WAKEUP: ${frame.wakeup_chronicle_log}`);
      }
      if (
        pendingElevatedCircuit !== null &&
        frame.assigned_role === 'SETTLEMENT_OPERATOR' &&
        wsRef !== null
      ) {
        const queued = pendingElevatedCircuit;
        clearPendingElevation();
        const seq = wsRef.sendCommand(queued);
        if (seq !== null) {
          pushAck(
            true,
            `TX #${seq} COMMIT_CIRCUIT ${queued.formation_id} (auto-elevated to SETTLEMENT_OPERATOR)`,
          );
          workbenchRef?.notifyAutoDispatched(seq);
        } else {
          workbenchRef?.notifyDispatchAborted(
            'WebSocket disconnected before elevated COMMIT_CIRCUIT could be sent.',
          );
        }
      }
      renderTopBar();
      renderDomeHud();
      break;

    case 'SKY_OBSERVATION':
      state.liveStreamReceived = true;
      state.sky = frame;
      state.epochId = frame.epoch_id;
      state.civLabel = formatCivLabel(frame.civ_number);
      renderTopBar();
      renderDomeHud();
      renderTelemetryMatrix();
      break;

    case 'SETTLEMENT_UPDATE':
      state.epochId = frame.epoch_id;
      state.settlements = frame.settlements;
      renderSettlements();
      break;

    case 'EPOCH_EVENT': {
      state.events.unshift(frame);
      if (state.events.length > 48) state.events.pop();
      pushAck(true, `EPOCH_EVENT [${frame.event_code}] ${frame.headline}`);
      if (state.archiveTab === 'EVENTS') renderArchive();
      break;
    }

    case 'COMMAND_ACK': {
      const base = `#${frame.client_seq} [${frame.code}] ${frame.message}`;
      if (frame.circuit_eval) {
        const ce = frame.circuit_eval;
        pushAck(
          frame.accepted,
          `${base} | ${ce.formation_id}: ${ce.gate_count} gates, ${ce.total_soldiers} soldiers, bits=[${ce.output_bits.join('')}] val=${ce.output_unsigned_value}, faults_fixed=${ce.soldier_faults_corrected}`,
        );
      } else {
        pushAck(frame.accepted, base);
      }
      workbenchRef?.handleServerAck({
        clientSeq: frame.client_seq,
        accepted: frame.accepted,
        code: frame.code,
        message: frame.message,
        circuitEval: frame.circuit_eval,
      });
      break;
    }

    case 'HEARTBEAT_ACK':
      break;
  }
}

async function bootstrap(): Promise<void> {
  const root = document.getElementById('app');
  if (!root) throw new Error('Missing #app root container');
  mountShell(root);

  // Initialize dual-mode renderer (WebGPU WGSL -> Canvas2D Astrolabe fallback)
  const canvas = el<HTMLCanvasElement>('sky-canvas');
  const renderer = new CelestialSkyRenderer(canvas);
  state.rendererStatus = await renderer.init();

  // Initialize WebSocket client
  const ws = new ObservatoryWsClient(
    {
      role: state.role,
      playerHandle: 'watchman-web',
      settlementId: state.selectedSettlement,
    },
    {
      onStateChange: (connState, attempt, detail) => {
        state.connState = connState;
        state.connDetail = attempt > 0 ? `${detail} (attempt ${attempt})` : detail;
        if (connState !== 'CONNECTED' && pendingElevatedCircuit !== null) {
          clearPendingElevation();
          workbenchRef?.notifyDispatchAborted(`Link ${connState} while elevating role.`);
        }
        renderTopBar();
      },
      onFrame: handleServerFrame,
      onRttUpdate: (rttMs) => {
        state.rttMs = rttMs;
        renderTopBar();
      },
      onEpochJump: (prev, next) => {
        pushAck(true, `Epoch Wipe detected (${prev} -> ${next}); refreshing archive...`);
        void refreshHttpArchives(`epoch ${prev} -> ${next}`);
      },
    },
  );
  wsRef = ws;

  // Mount interactive Qin-1 human-formation circuit workbench
  const workbench = new Qin1Workbench(el('qin1-workbench-panel'), {
    getSettlementId: () => state.selectedSettlement,
    dispatchCircuit: (payload) => {
      if (state.connState !== 'CONNECTED') {
        pushAck(false, 'Link offline; cannot transmit COMMIT_CIRCUIT');
        return {
          status: 'OFFLINE',
          reason: `WebSocket is ${state.connState}. Reconnect to /ws to execute on the server.`,
        };
      }
      if (state.serverAssignedRole === 'SETTLEMENT_OPERATOR') {
        const seq = ws.sendCommand(payload);
        if (seq !== null) {
          pushAck(
            true,
            `TX #${seq} COMMIT_CIRCUIT ${payload.formation_id} (${payload.gates.length} gates, cycles=${payload.eval_cycles})`,
          );
          return { status: 'SENT', seq };
        }
        return {
          status: 'OFFLINE',
          reason: 'WebSocket socket closed before transmission.',
        };
      }
      // Auto-elevate from OBSERVATORY_WATCHER to SETTLEMENT_OPERATOR via mid-session CLIENT_HELLO
      clearPendingElevation();
      pendingElevatedCircuit = payload;
      pendingElevationTimer = window.setTimeout(() => {
        if (pendingElevatedCircuit !== null) {
          clearPendingElevation();
          workbenchRef?.notifyDispatchAborted(
            'Timed out waiting for SERVER_WELCOME confirming SETTLEMENT_OPERATOR elevation.',
          );
        }
      }, 5_000);
      state.role = 'SETTLEMENT_OPERATOR';
      ws.updateOptions({ role: 'SETTLEMENT_OPERATOR' }, false);
      pushAck(
        true,
        `Auto-elevating role to SETTLEMENT_OPERATOR to dispatch ${payload.formation_id}...`,
      );
      renderTopBar();
      return { status: 'ELEVATING' };
    },
  });
  workbenchRef = workbench;

  // Wire role controls
  const setRole = (nextRole: ClientRole): void => {
    if (state.role === nextRole) return;
    state.role = nextRole;
    ws.updateOptions({ role: nextRole }, false);
    pushAck(true, `Switched client role to ${nextRole}`);
    renderTopBar();
  };

  el('role-watcher').addEventListener('click', () => setRole('OBSERVATORY_WATCHER'));
  el('role-operator').addEventListener('click', () => setRole('SETTLEMENT_OPERATOR'));
  el('btn-switch-operator').addEventListener('click', () => setRole('SETTLEMENT_OPERATOR'));

  // Wire archive controls
  el('tab-chronicle').addEventListener('click', () => {
    state.archiveTab = 'CHRONICLE';
    renderArchive();
  });
  el('tab-monoliths').addEventListener('click', () => {
    state.archiveTab = 'MONOLITHS';
    renderArchive();
  });
  el('tab-events').addEventListener('click', () => {
    state.archiveTab = 'EVENTS';
    renderArchive();
  });
  el('btn-refresh-archive').addEventListener('click', () => {
    void refreshHttpArchives('manual refresh');
  });
  el<HTMLInputElement>('archive-search').addEventListener('input', (ev) => {
    state.archiveQuery = (ev.target as HTMLInputElement).value;
    renderArchive();
  });

  // Wire settlement & decree controls
  el<HTMLSelectElement>('sel-settlement').addEventListener('change', (ev) => {
    state.selectedSettlement = (ev.target as HTMLSelectElement).value || DEFAULT_SETTLEMENTS[0];
    ws.updateOptions({ settlementId: state.selectedSettlement }, false);
  });

  el<HTMLInputElement>('range-dehydrate').addEventListener('input', (ev) => {
    const pct = Number((ev.target as HTMLInputElement).value);
    state.dehydrateRatio = Math.max(0.1, Math.min(1.0, pct / 100));
    el('dehydrate-pct').textContent = `${pct}%`;
  });

  el('btn-dehydrate').addEventListener('click', () => {
    const seq = ws.sendCommand({
      cmd: 'DEHYDRATE',
      settlement_id: state.selectedSettlement,
      population_ratio: state.dehydrateRatio,
    });
    if (seq !== null) {
      pushAck(true, `TX #${seq} DEHYDRATE ${state.selectedSettlement} ratio=${state.dehydrateRatio.toFixed(2)}`);
    } else {
      pushAck(false, 'Link offline; cannot transmit DEHYDRATE');
    }
  });

  el('btn-rehydrate').addEventListener('click', () => {
    const seq = ws.sendCommand({
      cmd: 'REHYDRATE',
      settlement_id: state.selectedSettlement,
      vault_batch_id: null,
    });
    if (seq !== null) {
      pushAck(true, `TX #${seq} REHYDRATE ${state.selectedSettlement}`);
    } else {
      pushAck(false, 'Link offline; cannot transmit REHYDRATE');
    }
  });

  el('btn-engrave').addEventListener('click', () => {
    const titleInput = el<HTMLInputElement>('monolith-title');
    const bodyInput = el<HTMLTextAreaElement>('monolith-body');
    const stratumSel = el<HTMLSelectElement>('monolith-stratum');
    const title = titleInput.value.trim() || `${state.civLabel} Observation Note`;
    const inscription = bodyInput.value.trim();
    if (!inscription) {
      pushAck(false, 'Monolith inscription text cannot be empty');
      return;
    }
    const seq = ws.sendCommand({
      cmd: 'ENGRAVE_MONOLITH',
      settlement_id: state.selectedSettlement,
      stratum_tier: Number(stratumSel.value) || 1,
      title,
      inscription_payload: inscription,
      coords_lat_deg: state.sky.observer_lat_deg,
      coords_lon_deg: state.sky.observer_lon_deg,
    });
    if (seq !== null) {
      pushAck(true, `TX #${seq} ENGRAVE_MONOLITH "${title}"`);
      titleInput.value = '';
      bodyInput.value = '';
    } else {
      pushAck(false, 'Link offline; cannot transmit ENGRAVE_MONOLITH');
    }
  });

  const bindBitToggle = (id: string, key: 'bitA' | 'bitB' | 'carryIn'): void => {
    const btn = el<HTMLButtonElement>(id);
    btn.addEventListener('click', () => {
      state[key] = state[key] === 1 ? 0 : 1;
      btn.textContent = String(state[key]);
      btn.classList.toggle('bit-on', state[key] === 1);
    });
  };
  bindBitToggle('bit-a', 'bitA');
  bindBitToggle('bit-b', 'bitB');
  bindBitToggle('bit-c', 'carryIn');

  el('btn-half-adder').addEventListener('click', () => {
    const payload = buildQin1HalfAdderPreset(state.selectedSettlement, state.bitA, state.bitB);
    const seq = ws.sendCommand(payload);
    if (seq !== null) {
      pushAck(
        true,
        `TX #${seq} COMMIT_CIRCUIT ${payload.formation_id} inputs=[${state.bitA},${state.bitB}]`,
      );
    } else {
      pushAck(false, 'Link offline; cannot transmit COMMIT_CIRCUIT');
    }
  });

  el('btn-full-adder').addEventListener('click', () => {
    const payload = buildQin1FullAdderPreset(
      state.selectedSettlement,
      state.bitA,
      state.bitB,
      state.carryIn,
    );
    const seq = ws.sendCommand(payload);
    if (seq !== null) {
      pushAck(
        true,
        `TX #${seq} COMMIT_CIRCUIT ${payload.formation_id} inputs=[${state.bitA},${state.bitB},${state.carryIn}]`,
      );
    } else {
      pushAck(false, 'Link offline; cannot transmit COMMIT_CIRCUIT');
    }
  });

  // Initial render pass
  renderTopBar();
  renderDomeHud();
  renderTelemetryMatrix();
  renderSettlements();
  renderArchive();
  renderAckLog();

  // Connect WS and fetch initial HTTP archive snapshot
  ws.connect();
  void refreshHttpArchives('initial load');

  // Animation loop driving WebGPU / Astrolabe 2D viewport
  const t0 = performance.now();
  let lastPreviewDomUpdate = 0;
  const frameLoop = (now: number): void => {
    const timeSec = (now - t0) * 0.001;
    if (!state.liveStreamReceived) {
      state.sky = buildOfflinePreviewSnapshot(timeSec);
      if (now - lastPreviewDomUpdate >= 200) {
        lastPreviewDomUpdate = now;
        renderDomeHud();
        renderTelemetryMatrix();
      }
    }
    renderer.render(state.sky, timeSec);
    workbench.renderFrame(timeSec);
    window.requestAnimationFrame(frameLoop);
  };
  window.requestAnimationFrame(frameLoop);
}

void bootstrap();
