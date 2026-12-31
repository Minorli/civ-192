import { ObservatorySoundscape } from './audio/soundscape.ts';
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
  formatCatastropheText,
  formatChronicleOutcome,
  formatCivLabel,
  formatCivLabelFromRaw,
  formatElevation,
  formatEraLabel,
  formatFlux,
  formatGravityMag,
  formatOmega,
  formatPopulation,
  formatProgressionLevel,
  formatSettlementName,
  formatSnowPhase,
  formatStarName,
  formatTechEraText,
  formatTemp,
  formatTimeCompression,
} from './chronicle/formatters.ts';
import { ShipyardAndForecastPanel } from './exodus/shipyardAndForecast.ts';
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
import { PlanetaryMapPanel } from './planet/planetaryMap.ts';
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
  pioneerGreeting: string | null;
}

const DEFAULT_SETTLEMENTS = ['east-basin', 'west-rift', 'polar-abyss'];

const state: AppState = {
  role: 'OBSERVATORY_WATCHER',
  serverAssignedRole: 'OBSERVATORY_WATCHER',
  connState: 'CONNECTING',
  connDetail: '正在接入司天星轨通道',
  rttMs: null,
  seasonId: 1,
  epochId: 0,
  civLabel: formatCivLabel(0),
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
  rendererStatus: { mode: 'ASTROLABE_2D', reason: '正在校准赤道浑仪视口…' },
  pioneerGreeting: null,
};

function nowStamp(): string {
  const d = new Date();
  return d.toTimeString().slice(0, 8);
}

function formatConnStateLabel(connState: ConnectionState): string {
  switch (connState) {
    case 'CONNECTED':
      return '星轨已通';
    case 'CONNECTING':
      return '接入星轨中';
    case 'RECONNECTING':
      return '重连星轨中';
    case 'OFFLINE':
      return '星轨断联';
  }
}

function formatRoleLabel(role: ClientRole): string {
  return role === 'SETTLEMENT_OPERATOR' ? '执政大夫' : '司天观星使';
}

function formatRendererReasonZh(status: RendererStatus): string {
  if (status.mode === 'WEBGPU') {
    return 'WebGPU 天球穹顶着色器已就绪（安全通道）';
  }
  if (!window.isSecureContext) {
    return '局域网明文通道自动启用高清赤道浑仪二十八宿星盘（经 Lucky HTTPS 反代可启 WebGPU）';
  }
  return '已启用高清赤道浑仪二十八宿星盘（Canvas2D 精密绘星）';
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
          <span class="cinnabar-seal-square" aria-hidden="true"><span>司天</span><span>监印</span></span>
          <div class="brand-titles">
            <span class="brand-calligraphy">第 一 九 二 号 文 明</span>
            <span class="brand-subtitle">钦天监 · 司天浑仪观星总览</span>
          </div>
        </div>
        <div class="status-strip">
          <span id="badge-civ" class="badge badge-brass">第 000 号文明</span>
          <span id="badge-level" class="badge">第一境 · 格物求索</span>
          <span id="badge-era" class="badge badge-stable">恒纪元 · 晷度有序</span>
          <span id="badge-catastrophe" class="badge">天象平顺</span>
          <span id="badge-exit" class="badge" style="display:none">EXIT · 离境红门</span>
          <span id="badge-exodus" class="badge badge-brass" style="display:none">远征千舰 0/1000</span>
          <span id="badge-hourglass" class="badge">沙漏 · 1.0x 常速</span>
          <button id="btn-audio-toggle" class="btn qin1-mini-btn" type="button">「礼乐：静默」</button>
          <span id="badge-conn" class="badge">
            <span id="conn-dot" class="dot"></span>
            <span id="conn-label">接入星轨中</span>
            <span id="conn-rtt" class="tag-muted tabular">-- ms</span>
          </span>
          <div class="role-toggle" role="group" aria-label="职司切换">
            <button id="role-watcher" class="role-btn active" type="button">「司天观星使（只读）」</button>
            <button id="role-operator" class="role-btn" type="button">「执政大夫（可颁政令）」</button>
          </div>
        </div>
      </header>

      <main class="main-grid">
        <section class="panel">
          <div class="panel-header">
            <span class="panel-title">卷壹 · 浑天二十八宿星晷仪</span>
            <span id="dome-stream-label" class="panel-meta">推演星轨（预览）</span>
          </div>
          <div class="dome-stage">
            <canvas id="sky-canvas" class="dome-canvas"></canvas>
            <div class="dome-hud-tl">
              <span id="hud-backend" class="hud-pill hud-pill-brass">绘星：校准中</span>
              <span id="hud-coords" class="hud-pill">东土 · 朝歌王畿 · 北纬 34.3° 东经 108.9°</span>
            </div>
            <div class="dome-hud-tr">
              <span id="hud-moon" class="hud-pill">巨月残影：未现</span>
              <span id="hud-snow" class="hud-pill">无霜雪</span>
            </div>
            <div class="dome-hud-bl">
              <span id="hud-year" class="hud-pill tabular">弈历 +0.000 载</span>
            </div>
            <div class="dome-hud-br">
              <span id="hud-omen" class="hud-pill" style="display:none">大凶示警 · 飞星不动</span>
            </div>
          </div>
          <div class="dome-footer">
            <span id="renderer-reason">正在校准赤道浑仪与图形通道…</span>
            <span>天道黑盒 · 仅示地表仰望天象，秘藏五百十二位真轨</span>
          </div>
        </section>

        <div class="telemetry-stack">
          <section class="panel">
            <div class="panel-header">
              <span class="panel-title">卷贰 · 三体真阳与飞星考</span>
              <span id="tick-label" class="panel-meta">第 0 世 · 刻漏 0</span>
            </div>
            <div class="panel-body">
              <div class="kpi-grid">
                <div class="kpi-cell">
                  <span class="kpi-label">地表辐照度</span>
                  <span id="kpi-flux" class="kpi-value">1361.0 W/m²</span>
                  <span class="kpi-sub">太阳总辐射通量</span>
                </div>
                <div class="kpi-cell">
                  <span class="kpi-label">地表气温</span>
                  <span id="kpi-temp-k" class="kpi-value">288.2 K</span>
                  <span id="kpi-temp-c" class="kpi-sub">+15.0 °C</span>
                </div>
                <div class="kpi-cell">
                  <span class="kpi-label">有效重力</span>
                  <span id="kpi-grav" class="kpi-value">9.810 m/s²</span>
                  <span id="kpi-grav-vec" class="kpi-sub">[0.00, 0.00, -9.81]</span>
                </div>
                <div class="kpi-cell">
                  <span class="kpi-label">大气霜雪相</span>
                  <span id="kpi-snow" class="kpi-value" style="font-size:12px">晴朗无雪</span>
                  <span id="kpi-watchers" class="kpi-sub">在线观星使：--</span>
                </div>
              </div>

              <div id="conservation-bar" class="conservation-bar">
                <span>天象守恒校验：真阳数 + 飞星数 = 叁</span>
                <span id="conservation-val" class="conservation-ok">1 真阳 + 2 飞星 = 3 [合契]</span>
              </div>

              <div class="table-wrap">
                <table class="tech-table">
                  <thead>
                    <tr>
                      <th>星曜</th>
                      <th>方位角</th>
                      <th>仰角</th>
                      <th>视直径</th>
                      <th>视星等</th>
                      <th>星象偏振</th>
                      <th>横向角速 (rad/s)</th>
                      <th>天象状态</th>
                    </tr>
                  </thead>
                  <tbody id="stars-tbody"></tbody>
                </table>
              </div>
            </div>
          </section>

          <section class="panel">
            <div class="panel-header">
              <span class="panel-title">卷叁 · 九州城邦生聚表</span>
              <span id="settlement-count" class="panel-meta">存续 0 邦</span>
            </div>
            <div class="panel-body">
              <div class="table-wrap">
                <table class="tech-table">
                  <thead>
                    <tr>
                      <th>城邦封邑</th>
                      <th>所属文明</th>
                      <th>苏醒生民</th>
                      <th>干仓卷席 / 容量</th>
                      <th>蓄水</th>
                      <th>储粮</th>
                      <th>干仓火险</th>
                      <th>地表温</th>
                      <th>存亡</th>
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
            <span class="panel-title">卷肆 · 深层地壳金石碑拓录</span>
            <div class="tab-bar">
              <button id="tab-chronicle" class="tab-btn active" type="button">编年史册</button>
              <button id="tab-monoliths" class="tab-btn" type="button">金石碑拓</button>
              <button id="tab-events" class="tab-btn" type="button">实时天变</button>
              <button id="btn-refresh-archive" class="btn qin1-mini-btn" type="button">刷录</button>
            </div>
          </div>
          <div class="panel-body">
            <div class="archive-toolbar">
              <input
                id="archive-search"
                class="input"
                type="search"
                placeholder="检索文明编号、浩劫天变、碑铭标题或铭文内容…"
              />
            </div>
            <div id="archive-list" class="archive-list"></div>
          </div>
        </article>

        <article class="panel">
          <div class="panel-header">
            <span class="panel-title">卷伍 · 朝歌司天政令虎符案</span>
            <span id="operator-status-label" class="cinnabar-seal stele-seal">仅限观星</span>
          </div>
          <div class="panel-body">
            <div id="observer-banner" class="observer-notice">
              <span>当前职司为「司天观星使（只读）」。如需颁布脱水政令、勒石刻碑或演阵算历，请切换为「执政大夫」。</span>
              <button id="btn-switch-operator" class="btn btn-brass" type="button">授执政虎符</button>
            </div>

            <div class="decree-grid" style="margin-top:10px">
              <div class="row">
                <label class="kpi-label" for="sel-settlement" style="min-width:86px">受诏城邦</label>
                <select id="sel-settlement" class="select row-grow">
                  <option value="east-basin">东土 · 朝歌王畿</option>
                  <option value="west-rift">西荒 · 裂谷深渊</option>
                  <option value="polar-abyss">北冥 · 极渊寒井</option>
                </select>
              </div>

              <div class="decree-card">
                <div class="decree-card-title">
                  <span>生民脱水与浸泡敕令</span>
                  <span class="tabular" id="dehydrate-pct">40%</span>
                </div>
                <div class="row">
                  <input id="range-dehydrate" class="slider row-grow" type="range" min="10" max="100" step="5" value="40" />
                  <button id="btn-dehydrate" class="btn btn-brass" type="button">颁脱水敕令</button>
                  <button id="btn-rehydrate" class="btn" type="button">启春水浸泡</button>
                </div>
              </div>

              <div class="decree-card">
                <div class="decree-card-title">
                  <span>深层地壳勒石刻碑</span>
                  <span class="cinnabar-seal stele-seal">跨世传承</span>
                </div>
                <div class="row">
                  <input id="monolith-title" class="input row-grow" type="text" placeholder="碑首标题（如：极星不动示警碑）" maxlength="80" />
                  <select id="monolith-stratum" class="select" style="width:136px">
                    <option value="1">第壹浅岩层</option>
                    <option value="2">第贰中岩层</option>
                    <option value="3">第叁深岩层</option>
                  </select>
                </div>
                <textarea id="monolith-body" class="textarea" placeholder="镌刻万年历法推演、飞星警示或本世文明遗训，以待后世文明发掘…"></textarea>
                <div class="row" style="justify-content:flex-end">
                  <button id="btn-engrave" class="btn btn-brass" type="button">勒石刻碑</button>
                </div>
              </div>

              <div class="decree-card">
                <div class="decree-card-title">
                  <span>秦一号人列算阵急令</span>
                  <span>白旗为阴(0) · 黑旗为阳(1)</span>
                </div>
                <div class="row">
                  <span class="kpi-label">甲</span>
                  <button id="bit-a" class="bit-toggle bit-on" type="button">1</button>
                  <span class="kpi-label">乙</span>
                  <button id="bit-b" class="bit-toggle bit-on" type="button">1</button>
                  <span class="kpi-label">进位</span>
                  <button id="bit-c" class="bit-toggle" type="button">0</button>
                  <button id="btn-half-adder" class="btn btn-brass row-grow" type="button">演半加器小阵（六卒）</button>
                  <button id="btn-full-adder" class="btn btn-brass row-grow" type="button">演全加器中阵（十五卒）</button>
                </div>
              </div>

              <div class="ack-console" id="ack-console" aria-live="polite"></div>
            </div>
          </div>
        </article>
      </section>

      <section class="panel" id="qin1-workbench-panel"></section>

      <section class="panel" id="planetary-map-panel"></section>

      <section class="panel" id="exodus-shipyard-panel"></section>

      <footer class="footer-note">
        <span>第 192 号文明 · 钦天监单端口多路复用（HTTP 观星台 + 二进制 /ws · 15秒双向心跳）</span>
        <span id="season-footer">第 1 宙季 · 已封存史卷：0 册</span>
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

  const exodusEl = el('badge-exodus');
  if (state.sky.exodus_ships_completed > 0 || state.sky.exodus_fleet_ignited) {
    exodusEl.style.display = 'inline-flex';
    exodusEl.textContent = state.sky.exodus_fleet_ignited
      ? '远征启航 · 千日同辉'
      : `远征千舰 ${state.sky.exodus_ships_completed}/1000`;
    exodusEl.className = state.sky.exodus_fleet_ignited
      ? 'badge badge-exit-active'
      : 'badge badge-brass';
  } else {
    exodusEl.style.display = 'none';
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

  el('conn-label').textContent = formatConnStateLabel(state.connState);
  el('conn-rtt').textContent = state.rttMs !== null ? `${state.rttMs} ms` : '-- ms';

  const isOp = state.role === 'SETTLEMENT_OPERATOR';
  el('role-watcher').classList.toggle('active', !isOp);
  el('role-operator').classList.toggle('active', isOp);

  el('observer-banner').style.display = isOp ? 'none' : 'flex';
  el('operator-status-label').textContent = isOp ? '虎符在握' : '仅限观星';

  const disableDecrees = !isOp || state.connState !== 'CONNECTED';
  el<HTMLButtonElement>('btn-dehydrate').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-rehydrate').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-engrave').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-half-adder').disabled = disableDecrees;
  el<HTMLButtonElement>('btn-full-adder').disabled = disableDecrees;
}

function renderDomeHud(): void {
  const s = state.sky;
  const siteName = formatSettlementName(s.settlement_id);
  el('dome-stream-label').textContent = state.liveStreamReceived
    ? `实况星流 · ${siteName}`
    : '推演星轨（离线预览）';

  el('hud-backend').textContent =
    state.rendererStatus.mode === 'WEBGPU' ? '绘星：WebGPU 穹顶' : '绘星：赤道浑仪星盘';
  el('renderer-reason').textContent = formatRendererReasonZh(state.rendererStatus);

  const latDir = s.observer_lat_deg >= 0 ? '北纬' : '南纬';
  const lonDir = s.observer_lon_deg >= 0 ? '东经' : '西经';
  el('hud-coords').textContent = `${siteName} · ${latDir} ${Math.abs(s.observer_lat_deg).toFixed(1)}° ${lonDir} ${Math.abs(s.observer_lon_deg).toFixed(1)}°`;

  const moonEl = el('hud-moon');
  moonEl.textContent = s.giant_moon_present ? '巨月残影：已现（占天四分）' : '巨月残影：未现';
  moonEl.className = s.giant_moon_present ? 'hud-pill hud-pill-brass' : 'hud-pill';

  const snowEl = el('hud-snow');
  snowEl.textContent = formatSnowPhase(s.snow_phase);
  snowEl.className = s.snow_phase !== 'NONE' ? 'hud-pill hud-pill-warn' : 'hud-pill';

  el('hud-year').textContent = `弈历 +${s.sim_time_years.toFixed(3)} 载`;

  const hasOmen = s.stars.some((st) => st.stationary_omen);
  const omenEl = el('hud-omen');
  if (hasOmen) {
    omenEl.style.display = 'inline-block';
    omenEl.className = 'hud-pill hud-pill-warn';
    omenEl.textContent = '大凶示警 · 飞星不动（角速趋零）';
  } else {
    omenEl.style.display = 'none';
  }
}

function renderTelemetryMatrix(): void {
  const s = state.sky;
  el('tick-label').textContent = `第 ${s.epoch_id} 世 · 刻漏 ${s.server_tick}`;
  el('kpi-flux').textContent = formatFlux(s.surface_radiative_flux_wm2);

  const temp = formatTemp(s.surface_temp_kelvin);
  el('kpi-temp-k').textContent = temp.k;
  el('kpi-temp-c').textContent = temp.c;

  el('kpi-grav').textContent = formatGravityMag(s.effective_gravity_vec);
  el('kpi-grav-vec').textContent = `[${s.effective_gravity_vec.map((n) => n.toFixed(2)).join(', ')}]`;

  const snowShort =
    s.snow_phase === 'NONE'
      ? '晴朗无雪'
      : s.snow_phase === 'WATER_SNOW'
        ? '初夜鹅毛雪'
        : s.snow_phase === 'DRY_ICE_SNOW'
          ? '凝黑干冰雪'
          : '氧氮云母雪';
  el('kpi-snow').textContent = snowShort;
  el('kpi-watchers').textContent = `在线观星使：${state.apiStatus?.watchers_online ?? '--'}`;

  let suns = 0;
  let flying = 0;
  for (const star of s.stars) {
    if (star.polarization_state === 'SOLAR_CORONA') suns += 1;
    else flying += 1;
  }
  const total = suns + flying;
  const consEl = el('conservation-val');
  consEl.textContent = `${suns} 真阳 + ${flying} 飞星 = ${total} [${total === 3 ? '合契' : '异变'}]`;
  consEl.className = total === 3 ? 'conservation-ok' : 'conservation-warn';

  el('stars-tbody').innerHTML = s.stars
    .map((st) => {
      const polClass = st.polarization_state === 'SOLAR_CORONA' ? 'tag-solar' : 'tag-flying';
      const polLabel = st.polarization_state === 'SOLAR_CORONA' ? '金乌真阳' : '银芒飞星';
      const flags: string[] = [];
      if (st.elevation_rad < 0) flags.push('地平之下');
      if (st.eclipsed) flags.push('天蚀蔽辉');
      if (st.stationary_omen) flags.push('飞星不动·大凶');
      const flagText = flags.length ? flags.join(' / ') : '朗照无碍';
      return `
        <tr class="${st.stationary_omen ? 'row-omen' : ''}">
          <td>${formatStarName(st.star_index)}</td>
          <td>${formatAzimuth(st.azimuth_rad)}</td>
          <td>${formatElevation(st.elevation_rad)}</td>
          <td>${formatAngularDiameter(st.angular_diameter_rad)}</td>
          <td>${st.apparent_magnitude.toFixed(2)}</td>
          <td class="${polClass}">${polLabel}</td>
          <td>${formatOmega(st.transverse_angular_vel)}</td>
          <td class="${st.stationary_omen ? 'tag-omen' : 'tag-muted'}">${flagText}</td>
        </tr>
      `;
    })
    .join('');
}

function renderSettlements(): void {
  const list = state.settlements;
  el('settlement-count').textContent = `存续 ${list.filter((s) => s.alive).length} / ${list.length || 0} 邦`;

  if (list.length === 0) {
    el('settlements-tbody').innerHTML = `
      <tr>
        <td colspan="9" class="tag-muted" style="text-align:center;padding:14px">
          静候司天主枢推送九州城邦生聚奏报…
        </td>
      </tr>
    `;
    return;
  }

  // Keep settlement dropdown synced with authoritative IDs while displaying classical Chinese names
  const sel = el<HTMLSelectElement>('sel-settlement');
  const existingVals = new Set(Array.from(sel.options).map((o) => o.value));
  for (const s of list) {
    if (!existingVals.has(s.settlement_id)) {
      const opt = document.createElement('option');
      opt.value = s.settlement_id;
      opt.textContent = formatSettlementName(s.settlement_id);
      sel.appendChild(opt);
      existingVals.add(s.settlement_id);
    }
  }

  el('settlements-tbody').innerHTML = list
    .map((s) => {
      const t = formatTemp(s.surface_temp_kelvin);
      const civText = s.civ_label ? formatCivLabelFromRaw(s.civ_label) : formatCivLabel(s.civ_number);
      return `
        <tr>
          <td>${escapeHtml(formatSettlementName(s.settlement_id))}</td>
          <td>${escapeHtml(civText)}</td>
          <td>${formatPopulation(s.awake_population)}</td>
          <td>${formatPopulation(s.dehydrated_rolls)} / ${formatPopulation(s.vault_capacity)}</td>
          <td>${s.water_reserves.toFixed(1)}</td>
          <td>${s.food_reserves.toFixed(1)}</td>
          <td class="${s.vault_fire_risk > 0.5 ? 'tag-omen' : 'tag-muted'}">${(s.vault_fire_risk * 100).toFixed(0)}%</td>
          <td>${t.k}</td>
          <td class="${s.alive ? 'tag-alive' : 'tag-dead'}">${s.alive ? '存续' : '覆灭'}</td>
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
      return `${c.civ_label} ${formatCivLabelFromRaw(c.civ_label)} ${c.outcome} ${c.catastrophe} ${c.peak_tech_stage} ${c.summary}`
        .toLowerCase()
        .includes(q);
    });
    if (entries.length === 0) {
      container.innerHTML = `<div class="empty-state">史册尚虚，未见契合检索条件的文明编年记载。</div>`;
      return;
    }
    container.innerHTML = entries
      .map(
        (c) => `
          <div class="archive-item">
            <div class="archive-item-head">
              <span class="tag-solar">${escapeHtml(formatCivLabelFromRaw(c.civ_label))} · ${escapeHtml(formatChronicleOutcome(c.outcome))}</span>
              <span class="tag-muted tabular">${escapeHtml(formatCatastropheText(c.catastrophe))} · 历 ${c.sim_time_years.toFixed(2)} 载</span>
            </div>
            <div class="archive-item-body">${escapeHtml(c.summary || `巅峰格物阶段：${formatTechEraText(c.peak_tech_stage)}`)}</div>
          </div>
        `,
      )
      .join('');
  } else if (state.archiveTab === 'MONOLITHS') {
    const monoliths = (state.apiChronicle?.monoliths ?? []).filter((m) => {
      if (!q) return true;
      return `${m.civ_label} ${formatCivLabelFromRaw(m.civ_label)} ${m.title} ${m.inscription} ${m.settlement_id} ${formatSettlementName(m.settlement_id)}`
        .toLowerCase()
        .includes(q);
    });
    if (monoliths.length === 0) {
      container.innerHTML = `<div class="empty-state">深层岩壁尚未掘出任何前世金石碑拓。</div>`;
      return;
    }
    container.innerHTML = monoliths
      .map(
        (m) => `
          <div class="archive-item monolith-stele">
            <div class="archive-item-head">
              <span class="archive-item-title">${escapeHtml(m.title)}</span>
              <span class="cinnabar-seal stele-seal">${m.is_cross_season_relic ? '太古遗刻' : '秘府碑拓'}</span>
            </div>
            <div class="archive-item-body">${escapeHtml(m.inscription)}</div>
            <div class="archive-item-head">
              <span class="${m.discovered_in_current_epoch ? 'tag-alive' : 'tag-solar'}">${escapeHtml(formatCivLabelFromRaw(m.civ_label))} · 第 ${m.stratum_tier} 岩层 · ${m.discovered_in_current_epoch ? '已发掘' : '深埋未出'}</span>
              <span class="tag-muted tabular">${escapeHtml(formatSettlementName(m.settlement_id))} (${m.coords_lat_deg.toFixed(1)}°, ${m.coords_lon_deg.toFixed(1)}°) · 风化度 ${(m.weathering * 100).toFixed(0)}%</span>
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
      container.innerHTML = `<div class="empty-state">本次观星尚未录得实时天变急报。</div>`;
      return;
    }
    container.innerHTML = evs
      .map(
        (ev) => `
          <div class="archive-item">
            <div class="archive-item-head">
              <span class="tag-omen">${escapeHtml(formatCivLabel(ev.civ_number))} · ${escapeHtml(ev.event_code)}</span>
              <span class="tag-muted tabular">弈历 +${ev.sim_time_years.toFixed(2)} 载</span>
            </div>
            <div class="archive-item-title">${escapeHtml(ev.headline)}</div>
            <div class="archive-item-body">${escapeHtml(ev.detail)}</div>
          </div>
        `,
      )
      .join('');
  }

  el('season-footer').textContent = `第 ${state.apiChronicle?.season_id ?? state.seasonId} 宙季 · 已封存史卷：${state.apiChronicle?.archived_seasons ?? 0} 册`;
}

function renderAckLog(): void {
  const box = el('ack-console');
  if (state.ackLog.length === 0) {
    box.innerHTML = `<span class="tag-muted">[就绪] 司天案几已备，静候政令回执…</span>`;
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
      state.civLabel = formatCivLabelFromRaw(status.civ_label);
    }
  }
  if (chronicle) {
    state.apiChronicle = chronicle;
  }
  renderTelemetryMatrix();
  renderArchive();
  syncSubPanels();
  if (status || chronicle) {
    pushAck(true, `秘府史册与碑拓已同步（${reason}）`);
  }
}

let workbenchRef: Qin1Workbench | null = null;
let planetPanelRef: PlanetaryMapPanel | null = null;
let exodusPanelRef: ShipyardAndForecastPanel | null = null;
let soundscapeRef: ObservatorySoundscape | null = null;

interface PendingElevatedCommand {
  payload: CommandPayload;
  label: string;
  onSent?: (seq: number, wasElevated: boolean) => void;
  onAbort?: (reason: string) => void;
}

let pendingElevatedQueue: PendingElevatedCommand[] = [];
let pendingElevationTimer: number | null = null;
let wsRef: ObservatoryWsClient | null = null;

function clearPendingElevation(abortReason?: string): void {
  const aborted = pendingElevatedQueue;
  pendingElevatedQueue = [];
  if (pendingElevationTimer !== null) {
    window.clearTimeout(pendingElevationTimer);
    pendingElevationTimer = null;
  }
  if (abortReason) {
    for (const item of aborted) {
      item.onAbort?.(abortReason);
    }
  }
}

function getSelectedSettlementSnap(): SettlementStateSnapshot | null {
  return state.settlements.find((s) => s.settlement_id === state.selectedSettlement) ?? null;
}

function syncSubPanels(): void {
  planetPanelRef?.updateData(
    state.sky,
    state.settlements,
    state.apiChronicle?.monoliths ?? [],
    state.apiChronicle?.pioneers ?? [],
  );
  exodusPanelRef?.updateData(state.sky, getSelectedSettlementSnap());
}

function dispatchWithAutoElevation(
  payload: CommandPayload,
  label: string,
  onSent?: (seq: number, wasElevated: boolean) => void,
  onAbort?: (reason: string) => void,
): { status: 'SENT'; seq: number } | { status: 'ELEVATING' } | { status: 'OFFLINE'; reason: string } {
  if (state.connState !== 'CONNECTED' || wsRef === null) {
    const reason = `司天星轨通道当前状态为「${formatConnStateLabel(state.connState)}」，暂无法颁布政令。`;
    pushAck(false, `星轨断联，无法发令：${label}`);
    return { status: 'OFFLINE', reason };
  }
  if (state.serverAssignedRole === 'SETTLEMENT_OPERATOR') {
    const seq = wsRef.sendCommand(payload);
    if (seq !== null) {
      pushAck(true, `已颁令 #${seq} · ${label}`);
      onSent?.(seq, false);
      return { status: 'SENT', seq };
    }
    return { status: 'OFFLINE', reason: '发令前通道意外中断。' };
  }
  // Auto-elevate from OBSERVATORY_WATCHER to SETTLEMENT_OPERATOR via mid-session CLIENT_HELLO
  pendingElevatedQueue.push({ payload, label, onSent, onAbort });
  if (pendingElevationTimer === null) {
    pendingElevationTimer = window.setTimeout(() => {
      clearPendingElevation('等待主枢授予执政大夫虎符超时。');
    }, 5_000);
  }
  state.role = 'SETTLEMENT_OPERATOR';
  wsRef.updateOptions({ role: 'SETTLEMENT_OPERATOR' }, false);
  pushAck(true, `正自动请授「执政大夫」虎符以颁行：${label}…`);
  renderTopBar();
  return { status: 'ELEVATING' };
}

function handleServerFrame(frame: ServerFrame): void {
  switch (frame.type) {
    case 'SERVER_WELCOME':
      state.seasonId = frame.season_id;
      state.epochId = frame.epoch_id;
      state.civLabel = formatCivLabelFromRaw(frame.current_civ_label);
      state.progressionLevel = frame.progression_level;
      state.serverAssignedRole = frame.assigned_role;
      state.sky.giant_moon_present = frame.giant_moon_present;
      state.sky.exodus_ships_completed = frame.exodus_ships_completed;
      state.sky.exodus_fleet_ignited = frame.exodus_fleet_ignited;
      state.pioneerGreeting = frame.pioneer_greeting;
      pushAck(true, `接入${state.civLabel}（当前职司：${formatRoleLabel(frame.assigned_role)}）`);
      if (frame.pioneer_greeting) {
        pushAck(true, `先贤迎语：${frame.pioneer_greeting}`);
      }
      if (frame.wakeup_chronicle_log) {
        pushAck(true, `苏醒纪要：${frame.wakeup_chronicle_log}`);
      }
      if (
        pendingElevatedQueue.length > 0 &&
        frame.assigned_role === 'SETTLEMENT_OPERATOR' &&
        wsRef !== null
      ) {
        const queued = pendingElevatedQueue;
        clearPendingElevation();
        for (const item of queued) {
          const seq = wsRef.sendCommand(item.payload);
          if (seq !== null) {
            pushAck(true, `已颁令 #${seq} · ${item.label}（已授执政虎符）`);
            item.onSent?.(seq, true);
          } else {
            item.onAbort?.('授符后通道断开，政令未能送达。');
          }
        }
      }
      renderTopBar();
      renderDomeHud();
      syncSubPanels();
      break;

    case 'SKY_OBSERVATION':
      state.liveStreamReceived = true;
      state.sky = frame;
      state.epochId = frame.epoch_id;
      state.civLabel = formatCivLabel(frame.civ_number);
      renderTopBar();
      renderDomeHud();
      renderTelemetryMatrix();
      syncSubPanels();
      break;

    case 'SETTLEMENT_UPDATE':
      state.epochId = frame.epoch_id;
      state.settlements = frame.settlements;
      renderSettlements();
      syncSubPanels();
      break;

    case 'EPOCH_EVENT': {
      state.events.unshift(frame);
      if (state.events.length > 48) state.events.pop();
      pushAck(true, `天变急报 [${frame.event_code}] ${frame.headline}`);
      if (frame.event_code.includes('MONOLITH')) {
        void refreshHttpArchives('碑拓异动');
      }
      if (state.archiveTab === 'EVENTS') renderArchive();
      break;
    }

    case 'COMMAND_ACK': {
      const base = `回执 #${frame.client_seq} [${frame.code}] ${frame.message}`;
      if (frame.circuit_eval) {
        const ce = frame.circuit_eval;
        pushAck(
          frame.accepted,
          `${base}｜算阵 ${ce.formation_id}：${ce.gate_count} 门电路、${ce.total_soldiers} 兵卒、旗码=[${ce.output_bits.join('')}] 值=${ce.output_unsigned_value}、纠错=${ce.soldier_faults_corrected}`,
        );
      } else {
        pushAck(frame.accepted, base);
      }
      if (frame.calendar_forecast) {
        exodusPanelRef?.setForecast(frame.calendar_forecast);
      }
      if (frame.accepted && frame.code.includes('MONOLITH')) {
        void refreshHttpArchives('勒石刻碑');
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

  // Initialize dual-mode renderer (WebGPU WGSL -> Canvas2D Equatorial Armillary)
  const canvas = el<HTMLCanvasElement>('sky-canvas');
  const renderer = new CelestialSkyRenderer(canvas);
  state.rendererStatus = await renderer.init();

  // Initialize procedural Guofeng ritual soundscape (starts muted until user toggles)
  const soundscape = new ObservatorySoundscape();
  soundscapeRef = soundscape;
  const audioBtn = el<HTMLButtonElement>('btn-audio-toggle');
  audioBtn.addEventListener('click', () => {
    void soundscape.toggle().then((isActive) => {
      audioBtn.textContent = isActive ? '「礼乐：编钟鸣」' : '「礼乐：静默」';
      audioBtn.classList.toggle('btn-brass', isActive);
    });
  });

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
        state.connDetail = attempt > 0 ? `${detail} (第 ${attempt} 次重试)` : detail;
        if (connState !== 'CONNECTED' && pendingElevatedQueue.length > 0) {
          clearPendingElevation(`授符途中星轨通道变为「${formatConnStateLabel(connState)}」。`);
        }
        renderTopBar();
      },
      onFrame: handleServerFrame,
      onRttUpdate: (rttMs) => {
        state.rttMs = rttMs;
        renderTopBar();
      },
      onEpochJump: (prev, next) => {
        pushAck(true, `纪元更迭（第 ${prev} 世 -> 第 ${next} 世），正在刷录秘府史册…`);
        void refreshHttpArchives(`第 ${prev} 世 -> 第 ${next} 世`);
      },
    },
  );
  wsRef = ws;

  // Mount interactive Qin-1 human-formation circuit workbench
  const workbench = new Qin1Workbench(el('qin1-workbench-panel'), {
    getSettlementId: () => state.selectedSettlement,
    dispatchCircuit: (payload) =>
      dispatchWithAutoElevation(
        payload,
        `演阵算历 ${payload.formation_id}（${payload.gates.length} 门，周期=${payload.eval_cycles}）`,
        (seq, wasElevated) => {
          soundscapeRef?.playQin1DrumDispatch();
          if (wasElevated) {
            workbenchRef?.notifyAutoDispatched(seq);
          }
        },
        (reason) => workbenchRef?.notifyDispatchAborted(reason),
      ),
  });
  workbenchRef = workbench;

  // Mount Panel 07: Planetary Terminator, Parallel Continents & Archaeology Map
  const planetPanel = new PlanetaryMapPanel(el('planetary-map-panel'), {
    onExcavateMonolith: (monolith) => {
      dispatchWithAutoElevation(
        {
          cmd: 'EXCAVATE_MONOLITH',
          settlement_id: state.selectedSettlement,
          monolith_id: monolith.numeric_id,
        },
        `发掘金石碑拓 #${monolith.numeric_id}《${monolith.title}》`,
        () => soundscapeRef?.playMonolithChisel(),
      );
    },
  });
  planetPanelRef = planetPanel;

  // Mount Panel 08: Finite-Bit Calendar Divergence Plot & 30x30 Exodus Orbital Shipyard
  const exodusPanel = new ShipyardAndForecastPanel(el('exodus-shipyard-panel'), {
    onRunForecast: (precisionBits) => {
      dispatchWithAutoElevation(
        {
          cmd: 'RUN_EPHEMERIS_FORECAST',
          settlement_id: state.selectedSettlement,
          precision_bits: precisionBits,
        },
        `推演 ${precisionBits} 位万年历法`,
      );
    },
    onUpgradeVault: () => {
      dispatchWithAutoElevation(
        {
          cmd: 'UPGRADE_VAULT',
          settlement_id: state.selectedSettlement,
        },
        `深掘干仓地窖（${formatSettlementName(state.selectedSettlement)}）`,
      );
    },
    onLaunchShips: (shipBatch) => {
      dispatchWithAutoElevation(
        {
          cmd: 'BUILD_EXODUS_SHIPS',
          settlement_id: state.selectedSettlement,
          ship_batch: shipBatch,
        },
        `督造远征星舰 +${shipBatch} 艘`,
      );
    },
    onIgniteFleet: () => {
      dispatchWithAutoElevation(
        {
          cmd: 'IGNITE_EXODUS_FLEET',
          settlement_id: state.selectedSettlement,
        },
        `千舰点火远征（${formatSettlementName(state.selectedSettlement)}）`,
        () => soundscapeRef?.playExodusIgnition(),
      );
    },
  });
  exodusPanelRef = exodusPanel;

  // Wire role controls
  const setRole = (nextRole: ClientRole): void => {
    if (state.role === nextRole) return;
    state.role = nextRole;
    ws.updateOptions({ role: nextRole }, false);
    pushAck(true, `已切换职司为「${formatRoleLabel(nextRole)}」`);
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
    void refreshHttpArchives('手动刷录');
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
      pushAck(
        true,
        `已颁令 #${seq} · 颁脱水敕令（${formatSettlementName(state.selectedSettlement)}，比例 ${Math.round(state.dehydrateRatio * 100)}%）`,
      );
    } else {
      pushAck(false, '星轨断联，无法颁行脱水敕令');
    }
  });

  el('btn-rehydrate').addEventListener('click', () => {
    const seq = ws.sendCommand({
      cmd: 'REHYDRATE',
      settlement_id: state.selectedSettlement,
      vault_batch_id: null,
    });
    if (seq !== null) {
      pushAck(true, `已颁令 #${seq} · 启春水浸泡（${formatSettlementName(state.selectedSettlement)}）`);
    } else {
      pushAck(false, '星轨断联，无法颁行浸泡敕令');
    }
  });

  el('btn-engrave').addEventListener('click', () => {
    const titleInput = el<HTMLInputElement>('monolith-title');
    const bodyInput = el<HTMLTextAreaElement>('monolith-body');
    const stratumSel = el<HTMLSelectElement>('monolith-stratum');
    const title = titleInput.value.trim() || `${state.civLabel}观星纪事`;
    const inscription = bodyInput.value.trim();
    if (!inscription) {
      pushAck(false, '碑铭正文不可为空，请镌刻观测纪事或警示遗训');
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
      soundscapeRef?.playMonolithChisel();
      pushAck(true, `已颁令 #${seq} · 勒石刻碑《${title}》`);
      titleInput.value = '';
      bodyInput.value = '';
    } else {
      pushAck(false, '星轨断联，无法勒石刻碑');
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
      soundscapeRef?.playQin1DrumDispatch();
      pushAck(true, `已颁令 #${seq} · 演半加器小阵（六卒）旗码=[${state.bitA},${state.bitB}]`);
    } else {
      pushAck(false, '星轨断联，无法传令演阵');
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
      soundscapeRef?.playQin1DrumDispatch();
      pushAck(
        true,
        `已颁令 #${seq} · 演全加器中阵（十五卒）旗码=[${state.bitA},${state.bitB},${state.carryIn}]`,
      );
    } else {
      pushAck(false, '星轨断联，无法传令演阵');
    }
  });

  // Initial render pass
  renderTopBar();
  renderDomeHud();
  renderTelemetryMatrix();
  renderSettlements();
  renderArchive();
  renderAckLog();
  syncSubPanels();

  // Connect WS and fetch initial HTTP archive snapshot
  ws.connect();
  void refreshHttpArchives('初次启卷');

  // Animation loop driving WebGPU / Equatorial Armillary viewport & Panels 06/07/08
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
        syncSubPanels();
      }
    }
    renderer.render(state.sky, timeSec);
    workbench.renderFrame(timeSec);
    planetPanel.renderFrame(timeSec);
    exodusPanel.renderFrame(timeSec);
    soundscape.updateState(state.sky, state.progressionLevel, now);
    window.requestAnimationFrame(frameLoop);
  };
  window.requestAnimationFrame(frameLoop);
}

void bootstrap();
