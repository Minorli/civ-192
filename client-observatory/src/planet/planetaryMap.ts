import type { MonolithRecord, PioneerRecord } from '../chronicle/apiClient.ts';
import { escapeHtml } from '../chronicle/formatters.ts';
import type {
  CivilizationTechEra,
  SettlementStateSnapshot,
  SkyObservationSnapshot,
} from '../net/protocol.ts';

export interface PlanetaryMapCallbacks {
  onExcavateMonolith: (monolith: MonolithRecord) => void;
}

interface Vec3 {
  x: number;
  y: number;
  z: number;
}

interface SubSolarPoint {
  starIndex: number;
  latDeg: number;
  lonDeg: number;
  unitVec: Vec3;
  isSolar: boolean;
  eclipsed: boolean;
  stationaryOmen: boolean;
}

const GUOFENG = {
  lacquer: '#0D0A09',
  xuanInk: '#15110E',
  landFill: 'rgba(34, 26, 20, 0.72)',
  landRim: 'rgba(200, 155, 84, 0.44)',
  gridGold: 'rgba(200, 155, 84, 0.16)',
  gridMinor: 'rgba(200, 155, 84, 0.10)',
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

function degToRad(deg: number): number {
  return (deg * Math.PI) / 180;
}

function radToDeg(rad: number): number {
  return (rad * 180) / Math.PI;
}

function toChineseNumeral(n: number): string {
  const digits = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
  if (n >= 0 && n < 10) return digits[n];
  return String(n);
}

function formatCivNumberCn(civNumber: number, fallbackLabel?: string): string {
  if (Number.isFinite(civNumber) && civNumber >= 0) {
    return `第 ${String(Math.floor(civNumber)).padStart(3, '0')} 号文明`;
  }
  const match = fallbackLabel?.match(/(\d+)/);
  if (match) {
    return `第 ${match[1].padStart(3, '0')} 号文明`;
  }
  return fallbackLabel ? fallbackLabel : '未纪号文明';
}

function formatSettlementNameCn(settlementId: string): string {
  const key = settlementId.toLowerCase();
  if (key.includes('east') || key.includes('zhaoge') || key.includes('basin')) {
    return '东土·朝歌王畿';
  }
  if (key.includes('west') || key.includes('rift')) {
    return '西荒·裂谷深渊';
  }
  if (key.includes('polar') || key.includes('north') || key.includes('abyss')) {
    return '北冥·极渊寒井';
  }
  return settlementId;
}

function formatSageCn(raw: string): string {
  const trimmed = raw.trim();
  if (!trimmed) return '未署名先贤';
  const low = trimmed.toLowerCase();
  if (low.includes('wen') || trimmed.includes('文王')) return '周文王';
  if (low.includes('mozi') || low.includes('mo tzu') || trimmed.includes('墨子')) return '墨子';
  if (low.includes('copernicus') || trimmed.includes('哥白尼')) return '哥白尼';
  if (low.includes('neumann') || trimmed.includes('诺伊曼')) return '冯·诺伊曼';
  if (low.includes('einstein') || trimmed.includes('爱因斯坦')) return '爱因斯坦';
  if (low.includes('newton') || trimmed.includes('牛顿')) return '牛顿';
  if (low.includes('qin') || low.includes('ying zheng') || trimmed.includes('秦皇')) return '秦始皇';
  return trimmed;
}

function formatTechEraCn(era: CivilizationTechEra): string {
  switch (era) {
    case 'BONFIRE_GNOMON':
      return '篝火圭表';
    case 'WARRING_STATES_BRONZE':
      return '战国青铜';
    case 'EASTERN_HAN_CELESTIAL_SPHERE':
      return '东汉浑天';
    case 'STEAM_RAIL_PARALLAX':
      return '蒸汽测距';
    case 'RENAISSANCE_GOTHIC_SPIRE':
      return '文艺尖塔';
    case 'QIN_EMPIRE_HUMAN_COMPUTER':
      return '秦一军阵';
    case 'MODERN_GLOBAL_NETWORK':
      return '电报互联';
    case 'ATOMIC_INFORMATION_PENDULUM':
      return '原子钟摆';
    case 'INTERSTELLAR_EXODUS_SHIPYARD':
      return '远征造舰';
  }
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
  ctx.lineWidth = 1.4;
  for (const c of corners) {
    ctx.beginPath();
    ctx.moveTo(c.ox + c.dx * s, c.oy);
    ctx.lineTo(c.ox, c.oy);
    ctx.lineTo(c.ox, c.oy + c.dy * s);
    ctx.moveTo(c.ox + c.dx * i, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * s, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * s, c.oy + c.dy * (i + 4));
    ctx.moveTo(c.ox + c.dx * i, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * i, c.oy + c.dy * s);
    ctx.lineTo(c.ox + c.dx * (i + 4), c.oy + c.dy * s);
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

function latLonToVec3(latDeg: number, lonDeg: number): Vec3 {
  const phi = degToRad(latDeg);
  const lam = degToRad(lonDeg);
  const cosPhi = Math.cos(phi);
  return {
    x: cosPhi * Math.cos(lam),
    y: cosPhi * Math.sin(lam),
    z: Math.sin(phi),
  };
}

/**
 * Converts a star's local topocentric (azimuth, elevation) observed from (lat, lon)
 * into its instantaneous sub-solar planetary ground point (unit vector + lat/lon).
 */
function starToSubSolar(
  obsLatDeg: number,
  obsLonDeg: number,
  azRad: number,
  elRad: number,
  starIndex: number,
  isSolar: boolean,
  eclipsed: boolean,
  stationaryOmen: boolean,
): SubSolarPoint {
  const phi = degToRad(obsLatDeg);
  const lam = degToRad(obsLonDeg);
  const sinPhi = Math.sin(phi);
  const cosPhi = Math.cos(phi);
  const sinLam = Math.sin(lam);
  const cosLam = Math.cos(lam);

  const cosEl = Math.cos(elRad);
  const dEast = Math.sin(azRad) * cosEl;
  const dNorth = Math.cos(azRad) * cosEl;
  const dUp = Math.sin(elRad);

  const x = dEast * -sinLam + dNorth * (-sinPhi * cosLam) + dUp * (cosPhi * cosLam);
  const y = dEast * cosLam + dNorth * (-sinPhi * sinLam) + dUp * (cosPhi * sinLam);
  const z = dNorth * cosPhi + dUp * sinPhi;

  const latDeg = radToDeg(Math.asin(Math.max(-1, Math.min(1, z))));
  const lonDeg = radToDeg(Math.atan2(y, x));
  return {
    starIndex,
    latDeg,
    lonDeg,
    unitVec: { x, y, z },
    isSolar,
    eclipsed,
    stationaryOmen,
  };
}

/** Stylized tectonic land polygons (non-Earth fictional Trisolaran super-continents). */
const CONTINENT_POLYGONS: Array<Array<[number, number]>> = [
  // 东土 · 朝歌王畿 / 秦一号平原
  [
    [48, 12], [68, 46], [108, 60], [142, 48], [154, 24],
    [138, 2], [110, -8], [78, -12], [58, -2],
  ],
  // 西荒 · 裂谷深渊
  [
    [-136, 42], [-102, 54], [-62, 40], [-42, 16], [-56, -16],
    [-82, -32], [-112, -24], [-132, 0],
  ],
  // 北冥极渊冰架与陨坑山脊
  [
    [-178, -64], [-125, -58], [-65, -62], [-12, -55], [44, -60],
    [102, -56], [156, -62], [178, -66], [178, -89], [-178, -89],
  ],
];

/**
 * 卷柒 · 坤舆三体晨昏九州堪舆图 & 残碑考古录
 */
export class PlanetaryMapPanel {
  private readonly root: HTMLElement;
  private readonly callbacks: PlanetaryMapCallbacks;
  private readonly canvas: HTMLCanvasElement;
  private readonly ctx: CanvasRenderingContext2D;
  private readonly metaEl: HTMLElement;
  private readonly monolithListEl: HTMLElement;
  private readonly pioneerListEl: HTMLElement;
  private readonly radioStatusEl: HTMLElement;

  private lastSky: SkyObservationSnapshot | null = null;
  private lastSettlements: SettlementStateSnapshot[] = [];
  private lastMonoliths: MonolithRecord[] = [];
  private lastPioneers: PioneerRecord[] = [];
  private lastRosterHash = '';

  constructor(container: HTMLElement, callbacks: PlanetaryMapCallbacks) {
    this.root = container;
    this.callbacks = callbacks;

    this.root.innerHTML = `
      <div class="panel-header" style="background:#15110E;border-bottom:1px solid #7A5A2B;font-family:${GUOFENG.serif}">
        <span class="panel-title" style="color:#EFE6D5;letter-spacing:0.1em">卷柒 · 坤舆三体晨昏九州堪舆图 &amp; 残碑考古录</span>
        <div class="planet-header-meta">
          <span id="planet-radio-badge" class="badge" style="border-color:#7A5A2B;color:#B8A88C;background:#0D0A09">跨洲烽燧电报：沉寂</span>
          <span id="planet-meta" class="panel-meta" style="color:#C89B54">已破译 0 通 · 深埋待掘 0 通</span>
        </div>
      </div>
      <div class="panel-body planet-body" style="background:#0D0A09;font-family:${GUOFENG.serif}">
        <div class="planet-canvas-wrap" style="border:1px solid #7A5A2B;background:#0D0A09">
          <canvas id="planet-map-canvas" class="planet-canvas"></canvas>
          <div class="planet-legend" style="border-top:1px solid rgba(200,155,84,0.22);background:#15110E;color:#B8A88C">
            <span class="planet-legend-item"><span class="p-swatch p-swatch-sun" style="background:#C89B54;border-color:#A83226"></span>阳面烈日域（金乌日轮）</span>
            <span class="planet-legend-item"><span class="p-swatch p-swatch-night" style="background:#1B3436;border-color:#4E8A7B"></span>背阳寒夜域（晨昏界）</span>
            <span class="planet-legend-item"><span class="p-swatch p-swatch-radio" style="background:#C89B54"></span>跨洲烽燧电报弧线</span>
            <span class="planet-legend-item"><span class="p-swatch p-swatch-buried" style="background:#C89B54;border-color:#EFE6D5"></span>深埋待掘</span>
            <span class="planet-legend-item"><span class="p-swatch p-swatch-found" style="background:#4E8A7B;border-color:#75B5A4"></span>已破译</span>
          </div>
        </div>
        <div class="planet-subgrid">
          <div class="planet-card" style="background:#15110E;border:1px solid #7A5A2B">
            <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
              <span>深层地壳残碑录</span>
              <span style="color:#B8A88C">遣司天考古队发掘碑拓</span>
            </div>
            <div id="planet-monolith-list" class="planet-roster-list"></div>
          </div>
          <div class="planet-card" style="background:#15110E;border:1px solid #7A5A2B">
            <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
              <span>先驱列传 · 史册留名</span>
              <span style="color:#B8A88C">跨季铭刻 · 薪火相传</span>
            </div>
            <div id="planet-pioneer-list" class="planet-roster-list"></div>
          </div>
        </div>
      </div>
    `;

    const canvas = this.root.querySelector<HTMLCanvasElement>('#planet-map-canvas');
    if (!canvas) throw new Error('缺失坤舆堪舆画布 #planet-map-canvas');
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('坤舆堪舆图 Canvas2D 绘图环境不可用');
    this.canvas = canvas;
    this.ctx = ctx;

    this.metaEl = this.root.querySelector('#planet-meta')!;
    this.monolithListEl = this.root.querySelector('#planet-monolith-list')!;
    this.pioneerListEl = this.root.querySelector('#planet-pioneer-list')!;
    this.radioStatusEl = this.root.querySelector('#planet-radio-badge')!;

    this.monolithListEl.addEventListener('click', (ev) => {
      const target = (ev.target as HTMLElement).closest<HTMLButtonElement>('[data-excavate-id]');
      if (!target) return;
      const numId = Number(target.dataset.excavateId);
      const found = this.lastMonoliths.find((m) => m.numeric_id === numId);
      if (found) {
        this.callbacks.onExcavateMonolith(found);
      }
    });
  }

  public updateData(
    sky: SkyObservationSnapshot,
    settlements: SettlementStateSnapshot[],
    monoliths: MonolithRecord[],
    pioneers: PioneerRecord[],
  ): void {
    this.lastSky = sky;
    this.lastSettlements = settlements;
    this.lastMonoliths = monoliths;
    this.lastPioneers = pioneers;

    const discovered = sky.discovered_monolith_count || monoliths.filter((m) => m.discovered_in_current_epoch).length;
    const unexcavated = sky.unexcavated_monolith_count || monoliths.filter((m) => !m.discovered_in_current_epoch).length;
    this.metaEl.textContent = `已破译 ${discovered} 通 · 深埋待掘 ${unexcavated} 通`;

    const anyRadio = settlements.some((s) => s.radio_unlocked);
    this.radioStatusEl.textContent = anyRadio
      ? '跨洲烽燧电报：已贯通'
      : '跨洲烽燧电报：沉寂';
    this.radioStatusEl.className = anyRadio ? 'badge badge-stable' : 'badge';
    this.radioStatusEl.style.borderColor = anyRadio ? '#4E8A7B' : '#7A5A2B';
    this.radioStatusEl.style.color = anyRadio ? '#75B5A4' : '#B8A88C';
    this.radioStatusEl.style.background = '#0D0A09';

    const rosterHash = `${monoliths.map((m) => `${m.numeric_id}:${m.discovered_in_current_epoch ? 1 : 0}:${m.is_cross_season_relic ? 1 : 0}`).join('|')}#${pioneers.length}:${pioneers[0]?.player_handle ?? ''}`;
    if (rosterHash !== this.lastRosterHash) {
      this.lastRosterHash = rosterHash;
      this.renderRosters();
    }
  }

  private renderRosters(): void {
    if (this.lastMonoliths.length === 0) {
      this.monolithListEl.innerHTML = `<div class="empty-state" style="color:#7E6E56">尚未探得先代文明残碑地层。</div>`;
    } else {
      this.monolithListEl.innerHTML = this.lastMonoliths
        .map((m) => {
          const statusStyle = m.discovered_in_current_epoch
            ? 'color:#75B5A4'
            : 'color:#C89B54';
          const statusLabel = m.discovered_in_current_epoch ? '已破译' : '深埋待掘';
          const relicTag = m.is_cross_season_relic
            ? ' <span style="color:#CC3E30;border:1px solid #A83226;padding:0 4px;margin-left:4px;font-size:10px">上古跨季遗珍</span>'
            : '';
          const latStr = `${Math.abs(m.coords_lat_deg).toFixed(1)}°${m.coords_lat_deg >= 0 ? '北' : '南'}`;
          const lonStr = `${Math.abs(m.coords_lon_deg).toFixed(1)}°${m.coords_lon_deg >= 0 ? '东' : '西'}`;
          return `
            <div class="planet-roster-item" style="border-color:rgba(200,155,84,0.2);background:#0D0A09">
              <div class="planet-roster-head">
                <span class="archive-item-title" style="color:#EFE6D5">${escapeHtml(m.title)}</span>
                <span style="${statusStyle}">${statusLabel}${relicTag}</span>
              </div>
              <div class="planet-roster-meta" style="color:#B8A88C">
                <span>${escapeHtml(formatCivNumberCn(-1, m.civ_label))} · 第${toChineseNumeral(m.stratum_tier)}层 · （${latStr}，${lonStr}）</span>
                <button
                  type="button"
                  class="btn ${m.discovered_in_current_epoch ? '' : 'btn-brass'} qin1-mini-btn"
                  data-excavate-id="${m.numeric_id}"
                  style="font-family:${GUOFENG.serif};${m.discovered_in_current_epoch ? 'border-color:#4E8A7B;color:#75B5A4' : 'border-color:#C89B54;color:#EFE6D5;background:rgba(168,50,38,0.22)'}"
                  ${m.discovered_in_current_epoch ? 'disabled' : ''}
                >${m.discovered_in_current_epoch ? '已破译' : '「遣司天考古队发掘碑拓」'}</button>
              </div>
            </div>
          `;
        })
        .join('');
    }

    if (this.lastPioneers.length === 0) {
      this.pioneerListEl.innerHTML = `<div class="empty-state" style="color:#7E6E56">先驱列传虚席以待首位破局贤者（周文王、墨子、哥白尼、冯·诺伊曼、第 192 号文明）。</div>`;
    } else {
      this.pioneerListEl.innerHTML = this.lastPioneers
        .map(
          (p) => `
            <div class="planet-roster-item" style="border-color:rgba(200,155,84,0.2);background:#0D0A09">
              <div class="planet-roster-head">
                <span style="color:#C89B54;font-weight:600">${escapeHtml(p.player_handle)}</span>
                <span style="color:#B8A88C">${escapeHtml(p.title)} · ${escapeHtml(formatCivNumberCn(p.civ_number, p.civ_label))}</span>
              </div>
              <div class="archive-item-body" style="color:#EFE6D5">${escapeHtml(p.milestone)}</div>
            </div>
          `,
        )
        .join('');
    }
  }

  public renderFrame(timeSec: number): void {
    const sky = this.lastSky;
    if (!sky) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const width = Math.max(1, this.canvas.clientWidth);
    const height = Math.max(1, this.canvas.clientHeight);
    const targetW = Math.round(width * dpr);
    const targetH = Math.round(height * dpr);
    if (this.canvas.width !== targetW || this.canvas.height !== targetH) {
      this.canvas.width = targetW;
      this.canvas.height = targetH;
    }

    const ctx = this.ctx;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    const padX = 48;
    const padY = 28;
    const mapW = Math.max(10, width - padX * 2);
    const mapH = Math.max(10, height - padY * 2);

    const project = (latDeg: number, lonDeg: number): [number, number] => {
      const clampedLon = Math.max(-180, Math.min(180, lonDeg));
      const clampedLat = Math.max(-90, Math.min(90, latDeg));
      const x = padX + ((clampedLon + 180) / 360) * mapW;
      const y = padY + ((90 - clampedLat) / 180) * mapH;
      return [x, y];
    };

    // Deep Black Lacquer background & Aged Xuan Ink chart plate
    ctx.fillStyle = GUOFENG.lacquer;
    ctx.fillRect(0, 0, width, height);

    ctx.fillStyle = GUOFENG.xuanInk;
    ctx.fillRect(padX, padY, mapW, mapH);

    // Subtle cartography title watermark at top center of margin
    ctx.font = `600 10px ${GUOFENG.serif}`;
    ctx.fillStyle = GUOFENG.gold;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('坤舆九州晨昏星晷图 · 北', width * 0.5, 13);
    ctx.fillText('南', width * 0.5, height - 12);

    ctx.fillText('西', 16, height * 0.5);
    ctx.fillText('东', width - 16, height * 0.5);

    // Compute live sub-solar ground points
    const subSolars: SubSolarPoint[] = sky.stars.map((st) =>
      starToSubSolar(
        sky.observer_lat_deg,
        sky.observer_lon_deg,
        st.azimuth_rad,
        st.elevation_rad,
        st.star_index,
        st.polarization_state === 'SOLAR_CORONA',
        st.eclipsed,
        st.stationary_omen,
      ),
    );

    // Render coarse-grid day/night solar scorching (阳面烈日域) vs cryogenic terminator (背阳寒夜域)
    const cols = 48;
    const rows = 24;
    const cw = mapW / cols;
    const ch = mapH / rows;
    for (let r = 0; r < rows; r++) {
      const lat = 90 - ((r + 0.5) / rows) * 180;
      for (let c = 0; c < cols; c++) {
        const lon = -180 + ((c + 0.5) / cols) * 360;
        const pVec = latLonToVec3(lat, lon);
        let solarIrr = 0;
        let flyingIrr = 0;
        for (const ss of subSolars) {
          const dot = pVec.x * ss.unitVec.x + pVec.y * ss.unitVec.y + pVec.z * ss.unitVec.z;
          if (dot > 0) {
            if (ss.isSolar) solarIrr += dot;
            else flyingIrr += dot * 0.25;
          }
        }
        if (solarIrr > 0.01) {
          const intensity = Math.min(1, solarIrr);
          const alpha = (0.06 + intensity * 0.26).toFixed(3);
          ctx.fillStyle =
            solarIrr > 1.05
              ? `rgba(168, 50, 38, ${alpha})`
              : `rgba(200, 155, 84, ${alpha})`;
          ctx.fillRect(padX + c * cw, padY + r * ch, cw + 0.5, ch + 0.5);
        } else {
          const alpha = (0.20 + (0.18 - Math.min(0.14, flyingIrr * 0.2))).toFixed(3);
          ctx.fillStyle = `rgba(22, 46, 48, ${alpha})`;
          ctx.fillRect(padX + c * cw, padY + r * ch, cw + 0.5, ch + 0.5);
        }
      }
    }

    // Stylized tectonic continent polygons (warm Xuan ink & antique gold coastline)
    ctx.save();
    for (const poly of CONTINENT_POLYGONS) {
      ctx.beginPath();
      poly.forEach(([lon, lat], idx) => {
        const [px, py] = project(lat, lon);
        if (idx === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      });
      ctx.closePath();
      ctx.fillStyle = GUOFENG.landFill;
      ctx.fill();
      ctx.strokeStyle = GUOFENG.landRim;
      ctx.lineWidth = 1.1;
      ctx.stroke();
    }
    ctx.restore();

    // Gold-inlay latitude/longitude graticule (every 30 deg)
    ctx.strokeStyle = GUOFENG.gridGold;
    ctx.lineWidth = 0.7;
    for (let lon = -180; lon <= 180; lon += 30) {
      const [x] = project(0, lon);
      ctx.beginPath();
      ctx.moveTo(x, padY);
      ctx.lineTo(x, padY + mapH);
      ctx.stroke();
    }
    for (let lat = -90; lat <= 90; lat += 30) {
      const [, y] = project(lat, 0);
      ctx.beginPath();
      ctx.moveTo(padX, y);
      ctx.lineTo(padX + mapW, y);
      ctx.stroke();
    }

    // Tropics (北回归线 / 南回归线)
    ctx.save();
    ctx.strokeStyle = 'rgba(200, 155, 84, 0.30)';
    ctx.lineWidth = 0.85;
    ctx.setLineDash([4, 4]);
    const [, ntY] = project(23.5, 0);
    ctx.beginPath();
    ctx.moveTo(padX, ntY);
    ctx.lineTo(padX + mapW, ntY);
    ctx.stroke();
    const [, stY] = project(-23.5, 0);
    ctx.beginPath();
    ctx.moveTo(padX, stY);
    ctx.lineTo(padX + mapW, stY);
    ctx.stroke();
    ctx.setLineDash([]);

    ctx.font = `500 8.5px ${GUOFENG.serif}`;
    ctx.fillStyle = 'rgba(200, 155, 84, 0.65)';
    ctx.textAlign = 'left';
    ctx.fillText('北回归线', padX + 6, ntY - 6);
    ctx.fillText('南回归线', padX + 6, stY + 8);
    ctx.restore();

    // Highlighted Equator (赤道线) & Prime Meridian
    ctx.strokeStyle = 'rgba(200, 155, 84, 0.50)';
    ctx.lineWidth = 1.05;
    const [, eqY] = project(0, 0);
    ctx.beginPath();
    ctx.moveTo(padX, eqY);
    ctx.lineTo(padX + mapW, eqY);
    ctx.stroke();
    const [pmX] = project(0, 0);
    ctx.beginPath();
    ctx.moveTo(pmX, padY);
    ctx.lineTo(pmX, padY + mapH);
    ctx.stroke();

    ctx.font = `600 9px ${GUOFENG.serif}`;
    ctx.fillStyle = GUOFENG.goldBright;
    ctx.textAlign = 'left';
    ctx.fillText('赤道线', padX + 6, eqY - 6);

    // Crisp terminator boundary contour for active SOLAR_CORONA stars
    for (const ss of subSolars) {
      if (!ss.isSolar) continue;
      ctx.strokeStyle = 'rgba(235, 209, 155, 0.68)';
      ctx.lineWidth = 1.25;
      ctx.setLineDash([5, 3]);
      ctx.beginPath();
      let penDown = false;
      let prevX = 0;
      for (let lon = -180; lon <= 180; lon += 4) {
        const lam = degToRad(lon);
        const denom = ss.unitVec.z;
        if (Math.abs(denom) < 0.01) {
          penDown = false;
          continue;
        }
        const tanPhi = -(ss.unitVec.x * Math.cos(lam) + ss.unitVec.y * Math.sin(lam)) / denom;
        const lat = radToDeg(Math.atan(tanPhi));
        const [tx, ty] = project(lat, lon);
        if (!penDown || Math.abs(tx - prevX) > mapW * 0.4) {
          ctx.moveTo(tx, ty);
          penDown = true;
        } else {
          ctx.lineTo(tx, ty);
        }
        prevX = tx;
      }
      ctx.stroke();
      ctx.setLineDash([]);
    }

    // Animated gold-dashed Inter-Continental Beacon Telegraphy arcs (跨洲烽燧电报弧线)
    const settlements = this.lastSettlements;
    const radioNodes = settlements.filter((s) => s.radio_unlocked && s.alive);
    if (radioNodes.length >= 2) {
      for (let i = 0; i < radioNodes.length; i++) {
        for (let j = i + 1; j < radioNodes.length; j++) {
          const [x1, y1] = project(radioNodes[i].latitude_deg, radioNodes[i].longitude_deg);
          const [x2, y2] = project(radioNodes[j].latitude_deg, radioNodes[j].longitude_deg);
          const mx = (x1 + x2) * 0.5;
          const my = Math.min(y1, y2) - Math.max(26, Math.hypot(x2 - x1, y2 - y1) * 0.19);

          ctx.strokeStyle = 'rgba(200, 155, 84, 0.72)';
          ctx.lineWidth = 1.3;
          ctx.setLineDash([6, 4]);
          ctx.beginPath();
          ctx.moveTo(x1, y1);
          ctx.quadraticCurveTo(mx, my, x2, y2);
          ctx.stroke();
          ctx.setLineDash([]);

          const t = (timeSec * 0.35 + i * 0.31 + j * 0.17) % 1;
          const inv = 1 - t;
          const px = inv * inv * x1 + 2 * inv * t * mx + t * t * x2;
          const py = inv * inv * y1 + 2 * inv * t * my + t * t * y2;
          ctx.fillStyle = GUOFENG.goldBright;
          ctx.beginPath();
          ctx.arc(px, py, 3, 0, Math.PI * 2);
          ctx.fill();
          ctx.strokeStyle = GUOFENG.cinnabar;
          ctx.lineWidth = 0.8;
          ctx.stroke();
        }
      }
    }

    // Sub-solar markers: 金乌日轮 (solar) / 银芒飞星印记 (flying star)
    for (const ss of subSolars) {
      const [sx, sy] = project(ss.latDeg, ss.lonDeg);
      ctx.save();
      if (ss.isSolar) {
        const outerR = 9 + Math.sin(timeSec * 2.8 + ss.starIndex) * 1.4;
        ctx.strokeStyle = 'rgba(200, 155, 84, 0.9)';
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.arc(sx, sy, outerR, 0, Math.PI * 2);
        ctx.stroke();

        // Classical Golden Crow solar rays
        for (let k = 0; k < 8; k++) {
          const ang = (k * Math.PI) / 4 + timeSec * 0.18;
          ctx.beginPath();
          ctx.moveTo(sx + Math.cos(ang) * 5.2, sy + Math.sin(ang) * 5.2);
          ctx.lineTo(sx + Math.cos(ang) * (outerR + 3), sy + Math.sin(ang) * (outerR + 3));
          ctx.stroke();
        }

        ctx.fillStyle = '#EFE6D5';
        ctx.beginPath();
        ctx.arc(sx, sy, 3.8, 0, Math.PI * 2);
        ctx.fill();
        ctx.strokeStyle = GUOFENG.cinnabar;
        ctx.lineWidth = 1.1;
        ctx.stroke();

        ctx.font = `600 9.5px ${GUOFENG.serif}`;
        ctx.fillStyle = GUOFENG.goldBright;
        ctx.textAlign = 'left';
        ctx.fillText(`金乌日轮${toChineseNumeral(ss.starIndex + 1)}`, sx + 14, sy + 2);
      } else {
        const starColor = ss.stationaryOmen ? GUOFENG.vermilion : GUOFENG.celadon;
        ctx.strokeStyle = starColor;
        ctx.fillStyle = starColor;
        ctx.lineWidth = 1;
        // 4-point silver flying star seal
        ctx.beginPath();
        ctx.moveTo(sx, sy - 5.5);
        ctx.lineTo(sx + 1.8, sy - 1.8);
        ctx.lineTo(sx + 5.5, sy);
        ctx.lineTo(sx + 1.8, sy + 1.8);
        ctx.lineTo(sx, sy + 5.5);
        ctx.lineTo(sx - 1.8, sy + 1.8);
        ctx.lineTo(sx - 5.5, sy);
        ctx.lineTo(sx - 1.8, sy - 1.8);
        ctx.closePath();
        ctx.fill();

        ctx.font = `500 9px ${GUOFENG.serif}`;
        ctx.fillStyle = starColor;
        ctx.textAlign = 'left';
        const tag = ss.stationaryOmen
          ? `飞星${toChineseNumeral(ss.starIndex + 1)}（驻天凶兆）`
          : `飞星${toChineseNumeral(ss.starIndex + 1)}`;
        ctx.fillText(tag, sx + 9, sy + 2);
      }
      ctx.restore();
    }

    // Plot Deep-Crust Monoliths (残碑印记)
    for (const m of this.lastMonoliths) {
      const [mx, my] = project(m.coords_lat_deg, m.coords_lon_deg);
      ctx.save();
      ctx.translate(mx, my);
      if (m.is_cross_season_relic) {
        ctx.strokeStyle = 'rgba(204, 62, 48, 0.78)';
        ctx.lineWidth = 1.1;
        ctx.beginPath();
        ctx.arc(0, 0, 8.5, 0, Math.PI * 2);
        ctx.stroke();
      }
      ctx.rotate(Math.PI * 0.25);
      if (m.discovered_in_current_epoch) {
        ctx.fillStyle = GUOFENG.jade;
        ctx.strokeStyle = GUOFENG.celadon;
      } else {
        const pulse = 0.65 + 0.35 * Math.sin(timeSec * 3.8 + m.numeric_id);
        ctx.fillStyle = `rgba(200, 155, 84, ${pulse.toFixed(2)})`;
        ctx.strokeStyle = GUOFENG.ivory;
      }
      ctx.lineWidth = 0.95;
      ctx.fillRect(-3.6, -3.6, 7.2, 7.2);
      ctx.strokeRect(-3.6, -3.6, 7.2, 7.2);
      ctx.restore();
    }

    // Plot parallel continental settlements with Chinese names, Civ #, Tech Era, Sage, Vault Tier
    for (const s of settlements) {
      const [sx, sy] = project(s.latitude_deg, s.longitude_deg);
      ctx.save();
      // Cinnabar or jade city seal beacon
      ctx.fillStyle = s.alive ? GUOFENG.jade : GUOFENG.cinnabar;
      ctx.strokeStyle = GUOFENG.ivory;
      ctx.lineWidth = 1.2;
      ctx.fillRect(sx - 4, sy - 4, 8, 8);
      ctx.strokeRect(sx - 4, sy - 4, 8, 8);

      // Subtle inner gold dot
      ctx.fillStyle = GUOFENG.goldBright;
      ctx.fillRect(sx - 1.2, sy - 1.2, 2.4, 2.4);

      const alignRight = s.longitude_deg > 70;
      const lx = alignRight ? sx - 10 : sx + 10;
      ctx.textAlign = alignRight ? 'right' : 'left';

      const civText = `${formatSettlementNameCn(s.settlement_id)} · ${formatCivNumberCn(s.civ_number, s.civ_label)}`;
      ctx.font = `600 10.5px ${GUOFENG.serif}`;
      ctx.fillStyle = GUOFENG.ivory;
      ctx.fillText(civText, lx, sy - 6);

      const sage = formatSageCn(s.active_sage_persona);
      ctx.font = `500 9px ${GUOFENG.serif}`;
      ctx.fillStyle = GUOFENG.gold;
      ctx.fillText(
        `${formatTechEraCn(s.tech_era)} · 干仓${toChineseNumeral(s.vault_depth_tier)}重 · ${sage}`,
        lx,
        sy + 7,
      );
      ctx.restore();
    }

    // Double bronze border + 4-corner fretwork (四角回纹角花)
    ctx.strokeStyle = GUOFENG.bronzeDim;
    ctx.lineWidth = 1.4;
    ctx.strokeRect(padX - 3, padY - 3, mapW + 6, mapH + 6);
    ctx.strokeStyle = GUOFENG.gold;
    ctx.lineWidth = 0.9;
    ctx.strokeRect(padX + 0.5, padY + 0.5, mapW - 1, mapH - 1);
    drawBronzeFretworkCorners(ctx, padX - 3, padY - 3, mapW + 6, mapH + 6, 12);

    // Coordinate axis labels in classical Chinese
    ctx.font = `500 9px ${GUOFENG.serif}`;
    ctx.fillStyle = GUOFENG.parchment;
    ctx.textAlign = 'center';
    for (const lon of [-180, -120, -60, 0, 60, 120, 180]) {
      const [x] = project(0, lon);
      const label = lon === 0 ? '本初' : lon > 0 ? `东${lon}°` : `西${Math.abs(lon)}°`;
      ctx.fillText(label, x, padY + mapH + 12);
    }
    ctx.textAlign = 'right';
    for (const lat of [90, 60, 30, 0, -30, -60, -90]) {
      const [, y] = project(lat, -180);
      const label = lat === 0 ? '赤道' : lat > 0 ? `北${lat}°` : `南${Math.abs(lat)}°`;
      ctx.fillText(label, padX - 7, y + 3);
    }
  }
}
