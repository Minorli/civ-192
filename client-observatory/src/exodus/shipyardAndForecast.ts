import {
  type CalendarForecastSnapshot,
  EXODUS_FLEET_TARGET_SHIPS,
  type EraClassification,
  type SettlementStateSnapshot,
  type SkyObservationSnapshot,
} from '../net/protocol.ts';

export interface ShipyardAndForecastCallbacks {
  onRunForecast: (precisionBits: number) => void;
  onUpgradeVault: () => void;
  onLaunchShips: (shipBatch: number) => void;
  onIgniteFleet: () => void;
}

const TEMP_HISTORY_MAX = 24;

const GUOFENG = {
  lacquer: '#0D0A09',
  xuanInk: '#15110E',
  gridGold: 'rgba(200, 155, 84, 0.16)',
  bronzeDim: '#7A5A2B',
  gold: '#C89B54',
  goldBright: '#EBD19B',
  cinnabar: '#A83226',
  vermilion: '#CC3E30',
  jade: '#4E8A7B',
  celadon: '#75B5A4',
  ivory: '#EFE6D5',
  parchment: '#B8A88C',
  inkDim: '#7E6E56',
  serif: '"Noto Serif SC", "STZhongsong", "Songti SC", "KaiTi", serif',
};

function toChineseNumeral(n: number): string {
  const map = ['零', '壹', '贰', '叁', '肆', '伍', '陆', '柒', '捌', '玖'];
  if (n >= 0 && n < 10) return map[n];
  return String(n);
}

function formatEraCn(era: EraClassification): string {
  return era === 'STABLE_ERA' ? '恒纪元' : '乱纪元';
}

function drawBronzeFretworkCorners(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  size: number,
): void {
  const s = size;
  const i = Math.max(4, Math.round(size * 0.45));
  const corners: Array<{ ox: number; oy: number; dx: number; dy: number }> = [
    { ox: x, oy: y, dx: 1, dy: 1 },
    { ox: x + w, oy: y, dx: -1, dy: 1 },
    { ox: x + w, oy: y + h, dx: -1, dy: -1 },
    { ox: x, oy: y + h, dx: 1, dy: -1 },
  ];

  ctx.save();
  ctx.strokeStyle = GUOFENG.gold;
  ctx.lineWidth = 1.3;
  for (const c of corners) {
    ctx.beginPath();
    ctx.moveTo(c.ox + c.dx * s, c.oy);
    ctx.lineTo(c.ox, c.oy);
    ctx.lineTo(c.ox, c.oy + c.dy * s);
    ctx.moveTo(c.ox + c.dx * i, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * s, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * s, c.oy + c.dy * (i + 3));
    ctx.moveTo(c.ox + c.dx * i, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * i, c.oy + c.dy * s);
    ctx.lineTo(c.ox + c.dx * (i + 3), c.oy + c.dy * s);
    ctx.stroke();

    ctx.fillStyle = GUOFENG.cinnabar;
    ctx.fillRect(
      c.ox + (c.dx > 0 ? 1 : -3.5),
      c.oy + (c.dy > 0 ? 1 : -3.5),
      2.5,
      2.5,
    );
  }
  ctx.restore();
}

/**
 * 卷捌 · 钦天《万年历》混沌推演谱 & 远征千舰星阵图
 */
export class ShipyardAndForecastPanel {
  private readonly root: HTMLElement;
  private readonly callbacks: ShipyardAndForecastCallbacks;

  private readonly forecastCanvas: HTMLCanvasElement;
  private readonly forecastCtx: CanvasRenderingContext2D;
  private readonly shipyardCanvas: HTMLCanvasElement;
  private readonly shipyardCtx: CanvasRenderingContext2D;

  private readonly blindSpotBadge: HTMLElement;
  private readonly divergenceBadge: HTMLElement;
  private readonly forecastMetaEl: HTMLElement;
  private readonly fleetCountEl: HTMLElement;
  private readonly fleetStatusBadge: HTMLElement;
  private readonly vaultTierEl: HTMLElement;
  private readonly launchBtn: HTMLButtonElement;
  private readonly igniteBtn: HTMLButtonElement;
  private readonly progressFillEl: HTMLElement;

  private tempHistory: number[] = [];
  private lastSampleTick = -1;
  private lastSky: SkyObservationSnapshot | null = null;
  private lastForecast: CalendarForecastSnapshot | null = null;
  private lastSettlement: SettlementStateSnapshot | null = null;

  constructor(container: HTMLElement, callbacks: ShipyardAndForecastCallbacks) {
    this.root = container;
    this.callbacks = callbacks;

    this.root.innerHTML = `
      <div class="panel-header" style="background:#15110E;border-bottom:1px solid #7A5A2B;font-family:${GUOFENG.serif}">
        <span class="panel-title" style="color:#EFE6D5;letter-spacing:0.1em">卷捌 · 钦天《万年历》混沌推演谱 &amp; 远征千舰星阵图</span>
        <span id="exodus-header-badge" class="badge badge-brass" style="border-color:#C89B54;color:#EBD19B;background:#0D0A09">远征舰阵：0 ／ 1000</span>
      </div>
      <div class="panel-body exodus-grid" style="background:#0D0A09;font-family:${GUOFENG.serif}">
        <div class="exodus-card" style="background:#15110E;border:1px solid #7A5A2B">
          <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
            <span>钦天监《万年历》有限算力推演谱</span>
            <span id="forecast-meta" class="tabular" style="color:#B8A88C;font-family:${GUOFENG.serif}">未行推演</span>
          </div>
          <div class="forecast-btn-row">
            <button type="button" class="btn qin1-mini-btn" data-bits="8" style="font-family:${GUOFENG.serif};border-color:#7A5A2B;color:#EFE6D5;background:#0D0A09">「文王八卦演历 · 捌位」</button>
            <button type="button" class="btn qin1-mini-btn" data-bits="16" style="font-family:${GUOFENG.serif};border-color:#7A5A2B;color:#EFE6D5;background:#0D0A09">「秦一号军阵 · 拾陆位」</button>
            <button type="button" class="btn qin1-mini-btn" data-bits="32" style="font-family:${GUOFENG.serif};border-color:#7A5A2B;color:#EFE6D5;background:#0D0A09">「墨子机关算筹 · 叁拾贰位」</button>
            <button type="button" class="btn btn-brass qin1-mini-btn" data-bits="64" style="font-family:${GUOFENG.serif};border-color:#C89B54;color:#EFE6D5;background:rgba(168,50,38,0.20)">「一九二超算证伪 · 陆拾肆位」</button>
          </div>
          <div class="forecast-status-row">
            <span id="badge-blind-spot" class="badge" style="font-family:${GUOFENG.serif};border-color:#7A5A2B;color:#B8A88C;background:#0D0A09">日食暗日盲区：未测</span>
            <span id="badge-divergence" class="badge" style="font-family:${GUOFENG.serif};border-color:#7A5A2B;color:#B8A88C;background:#0D0A09">「混沌发散指数」：未测</span>
          </div>
          <div class="exodus-canvas-wrap" style="border:1px solid #7A5A2B;background:#0D0A09">
            <canvas id="forecast-chart-canvas" class="forecast-canvas"></canvas>
          </div>
          <div class="forecast-legend" style="color:#B8A88C">
            <span class="planet-legend-item"><span class="p-swatch p-swatch-actual" style="background:#C89B54"></span>往昔实测温曲线</span>
            <span class="planet-legend-item"><span class="p-swatch p-swatch-pred" style="background:#75B5A4"></span>推演曲线（收敛青瓷）</span>
            <span class="planet-legend-item"><span class="p-swatch" style="background:#CC3E30"></span>失稳发散（朱砂警）</span>
            <span class="planet-legend-item"><span class="p-swatch p-swatch-o2" style="background:#CC3E30"></span>63K 氧氮液化死线</span>
            <span class="planet-legend-item"><span class="p-swatch p-swatch-co2" style="background:#C89B54"></span>195K 干冰凝结线</span>
          </div>
        </div>

        <div class="exodus-card" style="background:#15110E;border:1px solid #7A5A2B">
          <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
            <span>同步轨道叁拾乘叁拾（千舰）远征星阵图</span>
            <span id="shipyard-vault-tier" class="tabular" style="color:#B8A88C;font-family:${GUOFENG.serif}">石匮干仓：第叁重 ／ 玖重</span>
          </div>
          <div class="shipyard-top-row">
            <div class="progress-track" style="background:#0D0A09;border:1px solid #7A5A2B">
              <div id="exodus-progress-fill" class="progress-fill" style="width:0%;background:linear-gradient(90deg,#7A5A2B,#C89B54,#EBD19B)"></div>
            </div>
            <span id="shipyard-status-badge" class="badge" style="font-family:${GUOFENG.serif};border-color:#7A5A2B;color:#B8A88C;background:#0D0A09">星舰合围中</span>
          </div>
          <div class="exodus-canvas-wrap shipyard-canvas-wrap" style="border:1px solid #7A5A2B;background:#0D0A09">
            <canvas id="shipyard-matrix-canvas" class="shipyard-canvas"></canvas>
          </div>
          <div class="shipyard-actions">
            <button id="btn-upgrade-vault" type="button" class="btn" style="font-family:${GUOFENG.serif};border-color:#7A5A2B;color:#EFE6D5;background:#0D0A09">「深筑地下石匮干仓」</button>
            <button id="btn-launch-ships" type="button" class="btn btn-brass" style="font-family:${GUOFENG.serif};border-color:#C89B54;color:#EBD19B;background:#1D1712">「督造百艘星舰入轨」</button>
            <button id="btn-ignite-fleet" type="button" class="btn btn-danger" style="font-family:${GUOFENG.serif};border-color:#CC3E30;color:#EFE6D5;background:rgba(168,50,38,0.34)" disabled>「千舰齐燃 · 飞向星海」</button>
          </div>
        </div>
      </div>
    `;

    const fCanvas = this.root.querySelector<HTMLCanvasElement>('#forecast-chart-canvas');
    const sCanvas = this.root.querySelector<HTMLCanvasElement>('#shipyard-matrix-canvas');
    if (!fCanvas || !sCanvas) throw new Error('缺失卷捌画布元素');
    const fCtx = fCanvas.getContext('2d');
    const sCtx = sCanvas.getContext('2d');
    if (!fCtx || !sCtx) throw new Error('卷捌 Canvas2D 绘图环境不可用');

    this.forecastCanvas = fCanvas;
    this.forecastCtx = fCtx;
    this.shipyardCanvas = sCanvas;
    this.shipyardCtx = sCtx;

    this.blindSpotBadge = this.root.querySelector('#badge-blind-spot')!;
    this.divergenceBadge = this.root.querySelector('#badge-divergence')!;
    this.forecastMetaEl = this.root.querySelector('#forecast-meta')!;
    this.fleetCountEl = this.root.querySelector('#exodus-header-badge')!;
    this.fleetStatusBadge = this.root.querySelector('#shipyard-status-badge')!;
    this.vaultTierEl = this.root.querySelector('#shipyard-vault-tier')!;
    this.launchBtn = this.root.querySelector<HTMLButtonElement>('#btn-launch-ships')!;
    this.igniteBtn = this.root.querySelector<HTMLButtonElement>('#btn-ignite-fleet')!;
    this.progressFillEl = this.root.querySelector('#exodus-progress-fill')!;

    this.root.querySelectorAll<HTMLButtonElement>('[data-bits]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const bits = Number(btn.dataset.bits) || 8;
        this.callbacks.onRunForecast(bits);
      });
    });

    this.root.querySelector<HTMLButtonElement>('#btn-upgrade-vault')!.addEventListener('click', () => {
      this.callbacks.onUpgradeVault();
    });
    this.launchBtn.addEventListener('click', () => {
      this.callbacks.onLaunchShips(100);
    });
    this.igniteBtn.addEventListener('click', () => {
      this.callbacks.onIgniteFleet();
    });
  }

  public setForecast(forecast: CalendarForecastSnapshot): void {
    this.lastForecast = forecast;
    this.updateForecastBadges();
  }

  public updateData(
    sky: SkyObservationSnapshot,
    selectedSettlement: SettlementStateSnapshot | null,
  ): void {
    this.lastSky = sky;
    this.lastSettlement = selectedSettlement;

    if (sky.calendar_forecast) {
      this.lastForecast = sky.calendar_forecast;
    }

    if (sky.server_tick !== this.lastSampleTick) {
      this.lastSampleTick = sky.server_tick;
      this.tempHistory.push(sky.surface_temp_kelvin);
      if (this.tempHistory.length > TEMP_HISTORY_MAX) {
        this.tempHistory.shift();
      }
    }

    this.updateForecastBadges();

    const ships = Math.max(0, Math.min(EXODUS_FLEET_TARGET_SHIPS, sky.exodus_ships_completed));
    const ignited = sky.exodus_fleet_ignited;
    const pct = (ships / EXODUS_FLEET_TARGET_SHIPS) * 100;

    this.fleetCountEl.textContent = ignited
      ? '千舰齐燃：1000 ／ 1000'
      : `远征舰阵：${ships} ／ 1000`;
    this.fleetCountEl.className = ignited ? 'badge badge-exit-active' : 'badge badge-brass';
    this.fleetCountEl.style.borderColor = ignited ? '#CC3E30' : '#C89B54';
    this.fleetCountEl.style.color = ignited ? '#EFE6D5' : '#EBD19B';
    this.progressFillEl.style.width = `${pct.toFixed(1)}%`;

    if (ignited) {
      this.fleetStatusBadge.textContent = '千日齐明 · 飞向星海';
      this.fleetStatusBadge.className = 'badge badge-exit-active';
      this.fleetStatusBadge.style.borderColor = '#CC3E30';
      this.fleetStatusBadge.style.color = '#EFE6D5';
      this.fleetStatusBadge.style.background = 'rgba(168,50,38,0.35)';
    } else if (ships >= EXODUS_FLEET_TARGET_SHIPS) {
      this.fleetStatusBadge.textContent = '千舰就绪 · 待令点火';
      this.fleetStatusBadge.className = 'badge badge-brass';
      this.fleetStatusBadge.style.borderColor = '#C89B54';
      this.fleetStatusBadge.style.color = '#EBD19B';
      this.fleetStatusBadge.style.background = '#0D0A09';
    } else {
      this.fleetStatusBadge.textContent = `造舰合围（${pct.toFixed(0)}%）`;
      this.fleetStatusBadge.className = 'badge';
      this.fleetStatusBadge.style.borderColor = '#7A5A2B';
      this.fleetStatusBadge.style.color = '#B8A88C';
      this.fleetStatusBadge.style.background = '#0D0A09';
    }

    const tier = this.lastSettlement?.vault_depth_tier ?? 3;
    this.vaultTierEl.textContent = `石匮干仓：第${toChineseNumeral(tier)}重 ／ 玖重`;

    this.launchBtn.disabled = ignited || ships >= EXODUS_FLEET_TARGET_SHIPS;
    this.igniteBtn.disabled = ignited || ships < EXODUS_FLEET_TARGET_SHIPS;
  }

  private updateForecastBadges(): void {
    const fc = this.lastForecast;
    if (!fc) {
      this.forecastMetaEl.textContent = '未行推演';
      this.blindSpotBadge.textContent = '日食暗日盲区：未测';
      this.blindSpotBadge.className = 'badge';
      this.blindSpotBadge.style.borderColor = '#7A5A2B';
      this.blindSpotBadge.style.color = '#B8A88C';
      this.blindSpotBadge.style.background = '#0D0A09';
      this.divergenceBadge.textContent = '「混沌发散指数」：未测';
      this.divergenceBadge.className = 'badge';
      this.divergenceBadge.style.borderColor = '#7A5A2B';
      this.divergenceBadge.style.color = '#B8A88C';
      this.divergenceBadge.style.background = '#0D0A09';
      return;
    }

    this.forecastMetaEl.textContent = `${fc.precision_bits}位算筹 · 历限${fc.horizon_days.toFixed(0)}日 · ${formatEraCn(fc.predicted_era)}`;

    if (fc.eclipse_blind_spot_risk) {
      this.blindSpotBadge.textContent = '「日食暗日盲区凶兆」· 溯至第184号';
      this.blindSpotBadge.className = 'badge badge-alert';
      this.blindSpotBadge.style.borderColor = '#CC3E30';
      this.blindSpotBadge.style.color = '#EFE6D5';
      this.blindSpotBadge.style.background = 'rgba(168,50,38,0.34)';
    } else {
      this.blindSpotBadge.textContent = '日食盲区：天象明朗';
      this.blindSpotBadge.className = 'badge badge-stable';
      this.blindSpotBadge.style.borderColor = '#4E8A7B';
      this.blindSpotBadge.style.color = '#75B5A4';
      this.blindSpotBadge.style.background = '#0D0A09';
    }

    const div = fc.chaos_divergence_index;
    if (div >= 1.0) {
      this.divergenceBadge.textContent = `「混沌发散指数」：${div.toFixed(2)}（混沌不可解）`;
      this.divergenceBadge.className = 'badge badge-alert';
      this.divergenceBadge.style.borderColor = '#CC3E30';
      this.divergenceBadge.style.color = '#EFE6D5';
      this.divergenceBadge.style.background = 'rgba(168,50,38,0.34)';
    } else if (div >= 0.5) {
      this.divergenceBadge.textContent = `「混沌发散指数」：${div.toFixed(2)}（渐生偏离）`;
      this.divergenceBadge.className = 'badge badge-chaotic';
      this.divergenceBadge.style.borderColor = '#C89B54';
      this.divergenceBadge.style.color = '#EBD19B';
      this.divergenceBadge.style.background = '#0D0A09';
    } else {
      this.divergenceBadge.textContent = `「混沌发散指数」：${div.toFixed(2)}（暂告收敛）`;
      this.divergenceBadge.className = 'badge badge-stable';
      this.divergenceBadge.style.borderColor = '#4E8A7B';
      this.divergenceBadge.style.color = '#75B5A4';
      this.divergenceBadge.style.background = '#0D0A09';
    }
  }

  public renderFrame(timeSec: number): void {
    this.renderForecastChart();
    this.renderShipyardMatrix(timeSec);
  }

  private renderForecastChart(): void {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const width = Math.max(1, this.forecastCanvas.clientWidth);
    const height = Math.max(1, this.forecastCanvas.clientHeight);
    const targetW = Math.round(width * dpr);
    const targetH = Math.round(height * dpr);
    if (this.forecastCanvas.width !== targetW || this.forecastCanvas.height !== targetH) {
      this.forecastCanvas.width = targetW;
      this.forecastCanvas.height = targetH;
    }

    const ctx = this.forecastCtx;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Deep Black Lacquer backdrop
    ctx.fillStyle = GUOFENG.lacquer;
    ctx.fillRect(0, 0, width, height);

    const padL = 52;
    const padR = 16;
    const padT = 18;
    const padB = 24;
    const plotW = Math.max(10, width - padL - padR);
    const plotH = Math.max(10, height - padT - padB);

    // Xuan ink plot interior
    ctx.fillStyle = GUOFENG.xuanInk;
    ctx.fillRect(padL, padT, plotW, plotH);

    // Subtle bronze-gold grid
    ctx.strokeStyle = GUOFENG.gridGold;
    ctx.lineWidth = 0.6;
    for (let i = 1; i < 6; i++) {
      const gx = padL + (plotW * i) / 6;
      ctx.beginPath();
      ctx.moveTo(gx, padT);
      ctx.lineTo(gx, padT + plotH);
      ctx.stroke();
    }

    const pred = this.lastForecast?.predicted_temp_kelvin_curve ?? [];
    const actual = this.tempHistory;
    const allVals = [...actual, ...pred, 63.15, 273.15, 340];
    const minT = Math.max(0, Math.min(...allVals) - 20);
    const maxT = Math.max(...allVals) + 30;
    const spanT = Math.max(40, maxT - minT);

    const yForTemp = (k: number): number => padT + (1 - (k - minT) / spanT) * plotH;

    // Classical Chinese phase threshold lines
    const refs: Array<{ k: number; label: string; color: string }> = [
      { k: 63.15, label: '63K 氧氮液化死线', color: 'rgba(204, 62, 48, 0.56)' },
      { k: 194.65, label: '195K 干冰凝结线', color: 'rgba(200, 155, 84, 0.44)' },
      { k: 273.15, label: '273K 冰封线', color: 'rgba(117, 181, 164, 0.48)' },
    ];
    ctx.font = `500 8.5px ${GUOFENG.serif}`;
    for (const ref of refs) {
      if (ref.k < minT || ref.k > maxT) continue;
      const y = yForTemp(ref.k);
      ctx.strokeStyle = ref.color;
      ctx.lineWidth = 0.9;
      ctx.setLineDash([4, 3]);
      ctx.beginPath();
      ctx.moveTo(padL, y);
      ctx.lineTo(padL + plotW, y);
      ctx.stroke();
      ctx.setLineDash([]);
      ctx.fillStyle = ref.color;
      ctx.textAlign = 'right';
      ctx.fillText(`${Math.round(ref.k)}K`, padL - 6, y + 3);
      ctx.textAlign = 'left';
      ctx.fillText(ref.label, padL + 5, y - 4);
    }

    // Center divider separating observed vs forecast window
    const splitX = padL + plotW * 0.5;
    ctx.strokeStyle = 'rgba(200, 155, 84, 0.55)';
    ctx.lineWidth = 1.1;
    ctx.beginPath();
    ctx.moveTo(splitX, padT);
    ctx.lineTo(splitX, padT + plotH);
    ctx.stroke();

    ctx.fillStyle = GUOFENG.parchment;
    ctx.font = `500 9px ${GUOFENG.serif}`;
    ctx.textAlign = 'center';
    ctx.fillText('往昔实测', padL + plotW * 0.25, padT + plotH + 15);
    ctx.fillText('钦天推演历限', padL + plotW * 0.75, padT + plotH + 15);

    // Observed curve (gold #C89B54)
    if (actual.length > 0) {
      ctx.strokeStyle = GUOFENG.gold;
      ctx.lineWidth = 1.8;
      ctx.beginPath();
      actual.forEach((k, idx) => {
        const frac = actual.length === 1 ? 1 : idx / (actual.length - 1);
        const x = padL + frac * (plotW * 0.5);
        const y = yForTemp(k);
        if (idx === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      });
      ctx.stroke();

      const lastK = actual[actual.length - 1];
      ctx.fillStyle = GUOFENG.goldBright;
      ctx.beginPath();
      ctx.arc(splitX, yForTemp(lastK), 3.2, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = GUOFENG.cinnabar;
      ctx.lineWidth = 0.8;
      ctx.stroke();
    }

    // Predicted 12-point curve (vermilion #CC3E30 if chaotic divergence >= 1.0, celadon #75B5A4 otherwise)
    if (pred.length > 0) {
      const startK = actual.length > 0 ? actual[actual.length - 1] : pred[0];
      const divHigh = (this.lastForecast?.chaos_divergence_index ?? 0) >= 1.0;
      const curveColor = divHigh ? GUOFENG.vermilion : GUOFENG.celadon;
      ctx.strokeStyle = curveColor;
      ctx.lineWidth = 1.9;
      ctx.setLineDash([5, 3]);
      ctx.beginPath();
      ctx.moveTo(splitX, yForTemp(startK));
      pred.forEach((k, idx) => {
        const frac = (idx + 1) / pred.length;
        const x = splitX + frac * (plotW * 0.5);
        const y = yForTemp(k);
        ctx.lineTo(x, y);
      });
      ctx.stroke();
      ctx.setLineDash([]);

      ctx.fillStyle = divHigh ? GUOFENG.vermilion : GUOFENG.ivory;
      pred.forEach((k, idx) => {
        const frac = (idx + 1) / pred.length;
        const x = splitX + frac * (plotW * 0.5);
        const y = yForTemp(k);
        ctx.fillRect(x - 1.8, y - 1.8, 3.6, 3.6);
      });
    } else {
      ctx.fillStyle = GUOFENG.inkDim;
      ctx.font = `500 9.5px ${GUOFENG.serif}`;
      ctx.textAlign = 'center';
      ctx.fillText('请点选上方算筹位阶以起算《万年历》', splitX + plotW * 0.25, padT + plotH * 0.5);
    }

    // Vermilion seal stamp inside chart when eclipse blind spot risk triggers
    if (this.lastForecast?.eclipse_blind_spot_risk) {
      const stampText = '「日食暗日盲区凶兆」';
      ctx.save();
      ctx.font = `600 9px ${GUOFENG.serif}`;
      const tw = ctx.measureText(stampText).width;
      const sx = padL + plotW - tw - 14;
      const sy = padT + 8;
      ctx.fillStyle = 'rgba(168, 50, 38, 0.22)';
      ctx.fillRect(sx, sy, tw + 10, 17);
      ctx.strokeStyle = GUOFENG.vermilion;
      ctx.lineWidth = 1;
      ctx.strokeRect(sx + 0.5, sy + 0.5, tw + 9, 16);
      ctx.fillStyle = GUOFENG.ivory;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText(stampText, sx + (tw + 10) * 0.5, sy + 8.5);
      ctx.restore();
    }

    // Double bronze border + 4-corner fretwork
    ctx.strokeStyle = GUOFENG.bronzeDim;
    ctx.lineWidth = 1.2;
    ctx.strokeRect(padL - 2.5, padT - 2.5, plotW + 5, plotH + 5);
    ctx.strokeStyle = GUOFENG.gold;
    ctx.lineWidth = 0.85;
    ctx.strokeRect(padL + 0.5, padT + 0.5, plotW - 1, plotH - 1);
    drawBronzeFretworkCorners(ctx, padL - 2.5, padT - 2.5, plotW + 5, plotH + 5, 9);

    ctx.fillStyle = GUOFENG.ivory;
    ctx.font = `500 8.5px ${GUOFENG.serif}`;
    ctx.textAlign = 'right';
    ctx.fillText(`${Math.round(maxT)}K`, padL - 6, padT + 8);
    ctx.fillText(`${Math.round(minT)}K`, padL - 6, padT + plotH);
  }

  private renderShipyardMatrix(timeSec: number): void {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const width = Math.max(1, this.shipyardCanvas.clientWidth);
    const height = Math.max(1, this.shipyardCanvas.clientHeight);
    const targetW = Math.round(width * dpr);
    const targetH = Math.round(height * dpr);
    if (this.shipyardCanvas.width !== targetW || this.shipyardCanvas.height !== targetH) {
      this.shipyardCanvas.width = targetW;
      this.shipyardCanvas.height = targetH;
    }

    const ctx = this.shipyardCtx;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    // Deep Black Lacquer background
    ctx.fillStyle = GUOFENG.lacquer;
    ctx.fillRect(0, 0, width, height);

    const ships = Math.max(0, Math.min(EXODUS_FLEET_TARGET_SHIPS, this.lastSky?.exodus_ships_completed ?? 0));
    const ignited = this.lastSky?.exodus_fleet_ignited ?? false;

    const side = Math.min(width, height) - 32;
    const cx = width * 0.5;
    const cy = height * 0.5;
    const hw = side * 0.37;
    const cellSz = (hw * 2) / 30;
    const gap = Math.max(0.8, cellSz * 0.22);
    const dot = Math.max(1.2, cellSz - gap);

    // Subtle Xuan-ink backdrop inside matrix perimeter
    const frameHalf = hw + cellSz * 2.55;
    ctx.fillStyle = GUOFENG.xuanInk;
    ctx.fillRect(cx - frameHalf, cy - frameHalf, frameHalf * 2, frameHalf * 2);

    // Ignited solar gold-ivory dawn bloom halo
    if (ignited) {
      const pulse = 0.92 + 0.08 * Math.sin(timeSec * 2.4);
      const grad = ctx.createRadialGradient(cx, cy, hw * 0.14, cx, cy, side * 0.74);
      grad.addColorStop(0, `rgba(247, 233, 200, ${(0.44 * pulse).toFixed(3)})`);
      grad.addColorStop(0.5, `rgba(200, 155, 84, ${(0.22 * pulse).toFixed(3)})`);
      grad.addColorStop(0.8, `rgba(168, 50, 38, ${(0.08 * pulse).toFixed(3)})`);
      grad.addColorStop(1, 'rgba(13, 10, 9, 0)');
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, width, height);
    }

    // Core 30 x 30 square star-array matrix (900 主舰)
    for (let row = 0; row < 30; row++) {
      for (let col = 0; col < 30; col++) {
        const slot = row * 30 + col;
        const x = cx - hw + col * cellSz + gap * 0.5;
        const y = cy - hw + row * cellSz + gap * 0.5;
        if (slot < ships) {
          if (ignited) {
            ctx.fillStyle = '#F7EBD2';
          } else if (slot >= ships - 24) {
            const p = 0.58 + 0.42 * Math.sin(timeSec * 5.0 + slot * 0.5);
            ctx.fillStyle = `rgba(235, 209, 155, ${p.toFixed(2)})`;
          } else {
            ctx.fillStyle = GUOFENG.gold;
          }
          ctx.fillRect(x, y, dot, dot);
        } else {
          ctx.fillStyle = 'rgba(200, 155, 84, 0.08)';
          ctx.fillRect(x, y, dot, dot);
          ctx.strokeStyle = 'rgba(122, 90, 43, 0.28)';
          ctx.lineWidth = 0.45;
          ctx.strokeRect(x, y, dot, dot);
        }
      }
    }

    // Perimeter 100 escort ships (25 per edge, slots 900..999)
    const escortOff = hw + cellSz * 1.45;
    const escortHalf = hw * 0.90;
    const escortStep = (escortHalf * 2) / 25;
    for (let i = 0; i < 100; i++) {
      const sideIdx = Math.floor(i / 25);
      const idx = i % 25;
      const slot = 900 + i;
      let ex = cx;
      let ey = cy;
      if (sideIdx === 0) {
        ex = cx - escortHalf + (idx + 0.5) * escortStep;
        ey = cy - escortOff;
      } else if (sideIdx === 1) {
        ex = cx + escortOff;
        ey = cy - escortHalf + (idx + 0.5) * escortStep;
      } else if (sideIdx === 2) {
        ex = cx + escortHalf - (idx + 0.5) * escortStep;
        ey = cy + escortOff;
      } else {
        ex = cx - escortOff;
        ey = cy + escortHalf - (idx + 0.5) * escortStep;
      }
      if (slot < ships) {
        ctx.fillStyle = ignited ? '#FFF6E0' : GUOFENG.goldBright;
        ctx.fillRect(ex - dot * 0.5, ey - dot * 0.5, dot, dot);
      } else {
        ctx.fillStyle = 'rgba(122, 90, 43, 0.24)';
        ctx.fillRect(ex - dot * 0.5, ey - dot * 0.5, dot, dot);
      }
    }

    // Double bronze frame + 4-corner fretwork (四角回纹角花)
    ctx.strokeStyle = ignited ? 'rgba(247, 233, 200, 0.72)' : GUOFENG.bronzeDim;
    ctx.lineWidth = 1.4;
    ctx.strokeRect(cx - frameHalf, cy - frameHalf, frameHalf * 2, frameHalf * 2);
    ctx.strokeStyle = ignited ? 'rgba(235, 209, 155, 0.65)' : GUOFENG.gold;
    ctx.lineWidth = 0.8;
    ctx.strokeRect(cx - frameHalf + 3, cy - frameHalf + 3, frameHalf * 2 - 6, frameHalf * 2 - 6);
    drawBronzeFretworkCorners(ctx, cx - frameHalf, cy - frameHalf, frameHalf * 2, frameHalf * 2, 11);

    // Subtle Chinese matrix labels outside top/bottom of the square frame
    ctx.font = `500 9px ${GUOFENG.serif}`;
    ctx.fillStyle = ignited ? GUOFENG.goldBright : GUOFENG.parchment;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    if (cy - frameHalf >= 11) {
      ctx.fillText('同步轨道 · 叁拾乘叁拾正阵', cx, (cy - frameHalf) * 0.5);
    }
    if (height - (cy + frameHalf) >= 11) {
      ctx.fillText('九百主舰 · 百艘护卫 · 千舰齐燃', cx, cy + frameHalf + (height - (cy + frameHalf)) * 0.5);
    }
  }
}
