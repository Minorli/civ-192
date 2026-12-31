import type { SkyObservationSnapshot } from '../net/protocol.ts';

interface SnowParticle {
  x: number;
  y: number;
  speed: number;
  size: number;
  phase: number;
}

/**
 * 28 Chinese Lunar Mansions (二十八星宿) arranged counterclockwise/astronomically
 * across the four directional palaces:
 * - North (玄武七宿): 斗牛女虚危室壁
 * - East  (苍龙七宿): 角亢氐房心尾箕
 * - South (朱雀七宿): 井鬼柳星张翼轸
 * - West  (白虎七宿): 奎娄胃昴毕觜参
 * Ordered clockwise from North (0 deg) -> East (90 deg) -> South (180 deg) -> West (270 deg).
 */
const LUNAR_MANSIONS: ReadonlyArray<{ name: string; palace: 'N' | 'E' | 'S' | 'W' }> = [
  // North: 玄武 (centered around 0 deg, spanning -45..+45)
  { name: '虚', palace: 'N' },
  { name: '危', palace: 'N' },
  { name: '室', palace: 'N' },
  { name: '壁', palace: 'N' },
  // East: 苍龙 (7 mansions around 90 deg)
  { name: '角', palace: 'E' },
  { name: '亢', palace: 'E' },
  { name: '氐', palace: 'E' },
  { name: '房', palace: 'E' },
  { name: '心', palace: 'E' },
  { name: '尾', palace: 'E' },
  { name: '箕', palace: 'E' },
  // South: 朱雀 (7 mansions around 180 deg)
  { name: '井', palace: 'S' },
  { name: '鬼', palace: 'S' },
  { name: '柳', palace: 'S' },
  { name: '星', palace: 'S' },
  { name: '张', palace: 'S' },
  { name: '翼', palace: 'S' },
  { name: '轸', palace: 'S' },
  // West: 白虎 (7 mansions around 270 deg)
  { name: '奎', palace: 'W' },
  { name: '娄', palace: 'W' },
  { name: '胃', palace: 'W' },
  { name: '昴', palace: 'W' },
  { name: '毕', palace: 'W' },
  { name: '觜', palace: 'W' },
  { name: '参', palace: 'W' },
  // Remaining North: 玄武
  { name: '斗', palace: 'N' },
  { name: '牛', palace: 'N' },
  { name: '女', palace: 'N' },
];

const EARTHLY_BRANCHES: ReadonlyArray<{
  char: string;
  cardinal?: string;
  color: string;
}> = [
  { char: '子', cardinal: '子·北玄武', color: '#75B5A4' },
  { char: '丑', color: '#A6895B' },
  { char: '寅', color: '#A6895B' },
  { char: '卯', cardinal: '卯·东苍龙', color: '#8CC4B2' },
  { char: '辰', color: '#A6895B' },
  { char: '巳', color: '#A6895B' },
  { char: '午', cardinal: '午·南朱雀', color: '#E06452' },
  { char: '未', color: '#A6895B' },
  { char: '申', color: '#A6895B' },
  { char: '酉', cardinal: '酉·西白虎', color: '#EFE6D5' },
  { char: '戌', color: '#A6895B' },
  { char: '亥', color: '#A6895B' },
];

const STAR_HAN_LABELS = ['曜壹', '曜贰', '曜叁'];

const DUNHUANG_ASTERISMS: ReadonlyArray<ReadonlyArray<[number, number]>> = [
  // Stylized northern dipper-like silk threads (angleRad, normRadius)
  [
    [0.12, 0.34],
    [0.24, 0.39],
    [0.37, 0.42],
    [0.49, 0.48],
    [0.45, 0.59],
    [0.62, 0.62],
    [0.66, 0.51],
  ],
  [
    [1.82, 0.52],
    [1.98, 0.57],
    [2.14, 0.49],
    [2.29, 0.55],
  ],
  [
    [3.58, 0.44],
    [3.74, 0.53],
    [3.88, 0.64],
    [3.66, 0.68],
  ],
  [
    [5.05, 0.46],
    [5.22, 0.56],
    [5.39, 0.48],
    [5.51, 0.62],
    [5.28, 0.72],
  ],
];

const SERIF_FONT = '"Noto Serif SC", "STZhongsong", "Songti SC", "SimSun", serif';
const MONO_FONT = '"JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace';

/**
 * Museum-grade Chinese Equatorial Armillary & 28 Lunar Mansions Star Chart Renderer
 * (故宫赤道经纬浑天仪 · 敦煌二十八宿天球星盘).
 */
export class Astrolabe2DRenderer {
  private readonly canvas: HTMLCanvasElement;
  private readonly ctx: CanvasRenderingContext2D;
  private readonly snowPool: SnowParticle[];

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    const context = canvas.getContext('2d');
    if (!context) {
      throw new Error('Canvas2D context unavailable');
    }
    this.ctx = context;
    this.snowPool = Array.from({ length: 108 }, (_, idx) => ({
      x: ((idx * 73.13) % 100) / 100,
      y: ((idx * 37.91) % 100) / 100,
      speed: 0.028 + ((idx * 17) % 10) * 0.0075,
      size: 1.0 + ((idx * 13) % 5) * 0.58,
      phase: idx * 0.67,
    }));
  }

  public render(snapshot: SkyObservationSnapshot, timeSec: number): void {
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

    const cx = width * 0.5;
    const cy = height * 0.5;
    const minDim = Math.min(width, height);

    // Concentric bronze armillary proportions
    const outerBezelR = minDim * 0.468;
    const mansionInnerR = outerBezelR * 0.855;
    const branchInnerR = outerBezelR * 0.745;
    const radius = branchInnerR; // Celestial sky dome radius

    // Deep Xuan-black lacquer base with warm bronze ambient glow
    const bgGrad = ctx.createRadialGradient(cx, cy, radius * 0.35, cx, cy, minDim * 0.68);
    bgGrad.addColorStop(0, '#16100B');
    bgGrad.addColorStop(0.65, '#0D0A08');
    bgGrad.addColorStop(1, '#080605');
    ctx.fillStyle = bgGrad;
    ctx.fillRect(0, 0, width, height);

    // Subtle lacquer cross-sight lines extending to viewport edges
    ctx.save();
    ctx.strokeStyle = 'rgba(94, 71, 40, 0.22)';
    ctx.lineWidth = 0.8;
    ctx.beginPath();
    ctx.moveTo(cx, 8);
    ctx.lineTo(cx, height - 8);
    ctx.moveTo(8, cy);
    ctx.lineTo(width - 8, cy);
    ctx.stroke();
    ctx.restore();

    // Outer metallic bronze ring band (between branchInnerR and outerBezelR)
    this.renderBronzeArmillaryBezel(ctx, cx, cy, radius, mansionInnerR, outerBezelR);

    // Celestial dome thermal ink-lacquer gradient
    const tempK = snapshot.surface_temp_kelvin;
    const coldT = Math.max(0, Math.min(1, (220 - tempK) / 165));
    const hotT = Math.max(0, Math.min(1, (tempK - 320) / 360));
    const skyGrad = ctx.createRadialGradient(cx, cy, radius * 0.03, cx, cy, radius);
    if (
      hotT > 0.2 ||
      snapshot.active_catastrophe === 'GIANT_SUN_INFERNO' ||
      snapshot.active_catastrophe === 'DUAL_SUN_ZENITH' ||
      snapshot.active_catastrophe === 'TRI_SOLAR_ZENITH'
    ) {
      skyGrad.addColorStop(0, '#2B0D07');
      skyGrad.addColorStop(0.62, '#501A0F');
      skyGrad.addColorStop(1, '#8C2F18');
    } else if (coldT > 0.25 || snapshot.active_catastrophe === 'ETERNAL_NIGHT') {
      skyGrad.addColorStop(0, '#060A0D');
      skyGrad.addColorStop(0.68, '#0D1B21');
      skyGrad.addColorStop(1, '#19323B');
    } else {
      skyGrad.addColorStop(0, '#0A0807');
      skyGrad.addColorStop(0.66, '#17120D');
      skyGrad.addColorStop(1, '#281E14');
    }

    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, Math.PI * 2);
    ctx.clip();

    ctx.fillStyle = skyGrad;
    ctx.fillRect(cx - radius, cy - radius, radius * 2, radius * 2);

    // Delicate gilded altitude rings & 12-hour meridian radials
    this.renderCelestialGraticule(ctx, cx, cy, radius);

    // Dunhuang Star Atlas silk constellations + mineral starfield
    this.renderDunhuangStarfield(ctx, cx, cy, radius, snapshot.active_catastrophe === 'ETERNAL_NIGHT');

    // Giant Moon (巨月残影) with ink-wash lunar maria shading
    if (snapshot.giant_moon_present) {
      this.renderGiantMoon(ctx, cx, cy, radius, snapshot);
    }

    // Three Trisolaran Stars (金乌真阳 & 银芒飞星)
    for (const star of snapshot.stars) {
      this.renderCelestialBody(ctx, cx, cy, radius, star, timeSec);
    }

    // 30 x 30 (+ 100 escort) Synchronous-Orbit Exodus Star Array (三体远征千舰星阵)
    if (snapshot.exodus_ships_completed > 0) {
      this.renderExodusStarArray(
        ctx,
        cx,
        cy,
        radius,
        timeSec,
        Math.min(1000, snapshot.exodus_ships_completed),
        snapshot.exodus_fleet_ignited,
      );
    }

    // 3-Stage Freezing Atmospheric Snow (鹅毛瑞雪 -> 凝黑干冰 -> 淡蓝氧氮云母雪)
    if (snapshot.snow_phase !== 'NONE') {
      this.renderSnowOverlay(ctx, cx, cy, radius, snapshot.snow_phase, timeSec);
    }

    // Red EXIT horizon vignette (离境红光洞门)
    if (snapshot.exit_portal_active) {
      const pulse = 0.24 + 0.16 * Math.sin(timeSec * 3.1);
      const exitGrad = ctx.createRadialGradient(cx, cy, radius * 0.62, cx, cy, radius);
      exitGrad.addColorStop(0, 'rgba(168, 50, 38, 0)');
      exitGrad.addColorStop(1, `rgba(204, 62, 48, ${pulse.toFixed(2)})`);
      ctx.fillStyle = exitGrad;
      ctx.fillRect(cx - radius, cy - radius, radius * 2, radius * 2);
    }

    ctx.restore();

    // Inner gilded horizon ring bevel on top of clipped dome
    ctx.save();
    ctx.strokeStyle = '#C89B54';
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, Math.PI * 2);
    ctx.stroke();

    ctx.strokeStyle = 'rgba(229, 193, 123, 0.35)';
    ctx.lineWidth = 0.7;
    ctx.beginPath();
    ctx.arc(cx, cy, radius - 2.2, 0, Math.PI * 2);
    ctx.stroke();
    ctx.restore();
  }

  private renderBronzeArmillaryBezel(
    ctx: CanvasRenderingContext2D,
    cx: number,
    cy: number,
    domeR: number,
    mansionInnerR: number,
    outerBezelR: number,
  ): void {
    ctx.save();

    // Bronze ring body fill (annulus between domeR and outerBezelR)
    const ringGrad = ctx.createRadialGradient(cx, cy, domeR, cx, cy, outerBezelR);
    ringGrad.addColorStop(0, '#1B140E');
    ringGrad.addColorStop(0.45, '#221911');
    ringGrad.addColorStop(0.55, '#15100C');
    ringGrad.addColorStop(0.92, '#281D13');
    ringGrad.addColorStop(1, '#3D2C18');
    ctx.beginPath();
    ctx.arc(cx, cy, outerBezelR, 0, Math.PI * 2);
    ctx.arc(cx, cy, domeR, 0, Math.PI * 2, true);
    ctx.fillStyle = ringGrad;
    ctx.fill();

    // Double outer bronze-gold rims
    ctx.strokeStyle = '#C89B54';
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.arc(cx, cy, outerBezelR, 0, Math.PI * 2);
    ctx.stroke();

    ctx.strokeStyle = '#5E4728';
    ctx.lineWidth = 1.0;
    ctx.beginPath();
    ctx.arc(cx, cy, outerBezelR + 3.5, 0, Math.PI * 2);
    ctx.stroke();

    ctx.strokeStyle = 'rgba(200, 155, 84, 0.58)';
    ctx.lineWidth = 1.1;
    ctx.beginPath();
    ctx.arc(cx, cy, mansionInnerR, 0, Math.PI * 2);
    ctx.stroke();

    // 360-degree fine equatorial graduation ticks on outer bezel
    for (let deg = 0; deg < 360; deg += 5) {
      const rad = (deg * Math.PI) / 180;
      const isMajor = deg % 90 === 0;
      const isBranch = deg % 30 === 0;
      const r0 = outerBezelR - (isMajor ? 6 : isBranch ? 4.5 : 2.5);
      const r1 = outerBezelR;
      ctx.strokeStyle = isMajor ? '#E5C17B' : isBranch ? '#C89B54' : 'rgba(138, 108, 66, 0.45)';
      ctx.lineWidth = isMajor ? 1.4 : isBranch ? 1.0 : 0.7;
      ctx.beginPath();
      ctx.moveTo(cx + Math.sin(rad) * r0, cy - Math.cos(rad) * r0);
      ctx.lineTo(cx + Math.sin(rad) * r1, cy - Math.cos(rad) * r1);
      ctx.stroke();
    }

    // 28 Lunar Mansions radial dividers and inscriptions
    const mansionCount = LUNAR_MANSIONS.length;
    const mansionMidR = (mansionInnerR + outerBezelR) * 0.5;
    const mansionFontPx = Math.max(8.5, Math.min(11.5, (outerBezelR - mansionInnerR) * 0.54));

    for (let i = 0; i < mansionCount; i++) {
      const borderAngle = ((i - 0.5) / mansionCount) * Math.PI * 2;
      ctx.strokeStyle = 'rgba(94, 71, 40, 0.52)';
      ctx.lineWidth = 0.75;
      ctx.beginPath();
      ctx.moveTo(cx + Math.sin(borderAngle) * mansionInnerR, cy - Math.cos(borderAngle) * mansionInnerR);
      ctx.lineTo(cx + Math.sin(borderAngle) * (outerBezelR - 3), cy - Math.cos(borderAngle) * (outerBezelR - 3));
      ctx.stroke();

      const item = LUNAR_MANSIONS[i];
      const angle = (i / mansionCount) * Math.PI * 2;
      const tx = cx + Math.sin(angle) * mansionMidR;
      const ty = cy - Math.cos(angle) * mansionMidR;

      ctx.save();
      ctx.translate(tx, ty);
      ctx.rotate(angle);
      ctx.font = `600 ${mansionFontPx.toFixed(1)}px ${SERIF_FONT}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillStyle =
        item.palace === 'E'
          ? '#8CC4B2'
          : item.palace === 'S'
            ? '#E07A68'
            : item.palace === 'W'
              ? '#EFE6D5'
              : '#C89B54';
      ctx.fillText(item.name, 0, 0);
      ctx.restore();
    }

    // 12 Earthly Branches + Four Symbols cardinal ring (inner ring)
    const branchMidR = (domeR + mansionInnerR) * 0.5;
    const branchFontPx = Math.max(8.5, Math.min(11, (mansionInnerR - domeR) * 0.52));

    for (let i = 0; i < EARTHLY_BRANCHES.length; i++) {
      const b = EARTHLY_BRANCHES[i];
      const angle = (i / 12) * Math.PI * 2;
      const divAngle = ((i + 0.5) / 12) * Math.PI * 2;

      ctx.strokeStyle = 'rgba(94, 71, 40, 0.38)';
      ctx.lineWidth = 0.7;
      ctx.beginPath();
      ctx.moveTo(cx + Math.sin(divAngle) * domeR, cy - Math.cos(divAngle) * domeR);
      ctx.lineTo(cx + Math.sin(divAngle) * mansionInnerR, cy - Math.cos(divAngle) * mansionInnerR);
      ctx.stroke();

      const tx = cx + Math.sin(angle) * branchMidR;
      const ty = cy - Math.cos(angle) * branchMidR;

      ctx.save();
      ctx.translate(tx, ty);
      // Keep bottom cardinal upright for effortless readability
      if (i === 6) {
        ctx.rotate(0);
      } else if (i === 3) {
        ctx.rotate(Math.PI * 0.5);
      } else if (i === 9) {
        ctx.rotate(-Math.PI * 0.5);
      } else if (i === 0) {
        ctx.rotate(0);
      } else {
        ctx.rotate(angle);
      }

      if (b.cardinal && mansionInnerR - domeR >= 16) {
        ctx.font = `700 ${Math.max(8, branchFontPx - 0.6).toFixed(1)}px ${SERIF_FONT}`;
        ctx.fillStyle = b.color;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(b.cardinal, 0, 0);
      } else {
        ctx.font = `600 ${branchFontPx.toFixed(1)}px ${SERIF_FONT}`;
        ctx.fillStyle = b.color;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(b.char, 0, 0);
      }
      ctx.restore();
    }

    ctx.restore();
  }

  private renderCelestialGraticule(
    ctx: CanvasRenderingContext2D,
    cx: number,
    cy: number,
    radius: number,
  ): void {
    ctx.save();

    // 12 radial hour meridians
    ctx.strokeStyle = 'rgba(200, 155, 84, 0.14)';
    ctx.lineWidth = 0.75;
    for (let i = 0; i < 12; i++) {
      const a = (i / 12) * Math.PI * 2;
      ctx.beginPath();
      ctx.moveTo(cx, cy);
      ctx.lineTo(cx + Math.sin(a) * radius, cy - Math.cos(a) * radius);
      ctx.stroke();
    }

    // Cardinal brass hairlines
    ctx.strokeStyle = 'rgba(200, 155, 84, 0.30)';
    ctx.lineWidth = 0.9;
    ctx.beginPath();
    ctx.moveTo(cx - radius, cy);
    ctx.lineTo(cx + radius, cy);
    ctx.moveTo(cx, cy - radius);
    ctx.lineTo(cx, cy + radius);
    ctx.stroke();

    // Altitude circles (60 deg = 0.333R, 30 deg = 0.667R)
    ctx.strokeStyle = 'rgba(200, 155, 84, 0.28)';
    ctx.setLineDash([3, 4]);
    for (const frac of [0.333, 0.667]) {
      ctx.beginPath();
      ctx.arc(cx, cy, radius * frac, 0, Math.PI * 2);
      ctx.stroke();
    }
    ctx.setLineDash([]);

    // Zenith miniature brass reticle
    ctx.strokeStyle = 'rgba(229, 193, 123, 0.52)';
    ctx.lineWidth = 0.9;
    ctx.beginPath();
    ctx.arc(cx, cy, 4.5, 0, Math.PI * 2);
    ctx.stroke();

    // Delicate altitude inscriptions along meridian
    ctx.font = `400 8.5px ${SERIF_FONT}`;
    ctx.fillStyle = 'rgba(200, 155, 84, 0.58)';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.fillText('天顶', cx + 7, cy - 6);
    ctx.fillText('六十度', cx + 5, cy - radius * 0.333 + 8);
    ctx.fillText('三十度', cx + 5, cy - radius * 0.667 + 8);

    ctx.restore();
  }

  private renderDunhuangStarfield(
    ctx: CanvasRenderingContext2D,
    cx: number,
    cy: number,
    radius: number,
    isEternalNight: boolean,
  ): void {
    ctx.save();

    // Delicate Dunhuang golden-silk constellation linkages
    ctx.strokeStyle = isEternalNight ? 'rgba(117, 181, 164, 0.22)' : 'rgba(200, 155, 84, 0.16)';
    ctx.lineWidth = 0.7;
    for (const chain of DUNHUANG_ASTERISMS) {
      ctx.beginPath();
      for (let i = 0; i < chain.length; i++) {
        const [a, nr] = chain[i];
        const px = cx + Math.sin(a) * nr * radius;
        const py = cy - Math.cos(a) * nr * radius;
        if (i === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.stroke();

      for (const [a, nr] of chain) {
        const px = cx + Math.sin(a) * nr * radius;
        const py = cy - Math.cos(a) * nr * radius;
        ctx.fillStyle = isEternalNight ? 'rgba(220, 240, 246, 0.78)' : 'rgba(239, 230, 213, 0.55)';
        ctx.beginPath();
        ctx.arc(px, py, 1.35, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    // Scattered archival mineral stars
    ctx.fillStyle = isEternalNight ? 'rgba(225, 242, 250, 0.78)' : 'rgba(235, 216, 182, 0.42)';
    for (let i = 0; i < 54; i++) {
      const a = (i * 2.39996) % (Math.PI * 2);
      const r = Math.sqrt((i + 0.5) / 54) * radius * 0.95;
      const sx = cx + Math.cos(a) * r;
      const sy = cy + Math.sin(a) * r;
      const sz = i % 9 === 0 ? 1.45 : 0.85;
      ctx.beginPath();
      ctx.arc(sx, sy, sz, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.restore();
  }

  private renderGiantMoon(
    ctx: CanvasRenderingContext2D,
    cx: number,
    cy: number,
    radius: number,
    snapshot: SkyObservationSnapshot,
  ): void {
    const mElNorm = Math.max(0, 1 - Math.max(-0.1, snapshot.giant_moon_elevation_rad) / (Math.PI * 0.5));
    const mx = cx + Math.sin(snapshot.giant_moon_azimuth_rad) * mElNorm * radius;
    const my = cy - Math.cos(snapshot.giant_moon_azimuth_rad) * mElNorm * radius;
    const mr = radius * 0.31;

    ctx.save();
    const moonGrad = ctx.createRadialGradient(mx - mr * 0.25, my - mr * 0.25, mr * 0.08, mx, my, mr);
    moonGrad.addColorStop(0, 'rgba(239, 230, 213, 0.38)');
    moonGrad.addColorStop(0.55, 'rgba(150, 140, 126, 0.20)');
    moonGrad.addColorStop(1, 'rgba(21, 17, 14, 0.02)');
    ctx.beginPath();
    ctx.arc(mx, my, mr, 0, Math.PI * 2);
    ctx.fillStyle = moonGrad;
    ctx.fill();

    // Ink-wash lunar craters (月海墨晕)
    ctx.save();
    ctx.clip();
    const craters: ReadonlyArray<[number, number, number]> = [
      [-0.28, -0.18, 0.26],
      [0.16, -0.24, 0.19],
      [0.24, 0.18, 0.31],
      [-0.14, 0.32, 0.22],
    ];
    for (const [ox, oy, cr] of craters) {
      ctx.fillStyle = 'rgba(20, 16, 13, 0.22)';
      ctx.beginPath();
      ctx.arc(mx + ox * mr, my + oy * mr, cr * mr, 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.restore();

    ctx.strokeStyle = 'rgba(239, 230, 213, 0.34)';
    ctx.lineWidth = 0.9;
    ctx.beginPath();
    ctx.arc(mx, my, mr, 0, Math.PI * 2);
    ctx.stroke();

    ctx.font = `600 9px ${SERIF_FONT}`;
    ctx.fillStyle = 'rgba(239, 230, 213, 0.65)';
    ctx.textAlign = 'center';
    ctx.fillText('巨月残影', mx, my + mr + 11);
    ctx.restore();
  }

  private renderCelestialBody(
    ctx: CanvasRenderingContext2D,
    cx: number,
    cy: number,
    radius: number,
    star: SkyObservationSnapshot['stars'][number],
    timeSec: number,
  ): void {
    const elClamped = Math.max(-0.08, star.elevation_rad);
    const rn = Math.min(1.03, Math.max(0, 1 - elClamped / (Math.PI * 0.5)));
    const sx = cx + Math.sin(star.azimuth_rad) * rn * radius;
    const sy = cy - Math.cos(star.azimuth_rad) * rn * radius;
    const below = star.elevation_rad < 0;

    ctx.save();
    ctx.globalAlpha = below ? 0.34 : 1.0;

    if (star.polarization_state === 'SOLAR_CORONA') {
      // 金乌真阳: radiant golden-vermilion corona with classical solar flame filaments
      const discR = Math.max(7.5, Math.min(24, star.angular_diameter_rad * radius * 1.9 + 7));

      const outerGlow = ctx.createRadialGradient(sx, sy, discR * 0.3, sx, sy, discR * 3.8);
      outerGlow.addColorStop(0, 'rgba(255, 232, 178, 0.95)');
      outerGlow.addColorStop(0.24, 'rgba(218, 128, 62, 0.58)');
      outerGlow.addColorStop(0.55, 'rgba(168, 50, 38, 0.24)');
      outerGlow.addColorStop(1, 'rgba(168, 50, 38, 0)');
      ctx.fillStyle = outerGlow;
      ctx.beginPath();
      ctx.arc(sx, sy, discR * 3.8, 0, Math.PI * 2);
      ctx.fill();

      // Delicate rotating solar corona rays (金乌炎芒)
      ctx.save();
      ctx.translate(sx, sy);
      ctx.rotate(timeSec * 0.14 + star.star_index);
      const rays = 12;
      for (let i = 0; i < rays; i++) {
        const a = (i / rays) * Math.PI * 2;
        const len = discR * (i % 2 === 0 ? 1.95 : 1.48);
        ctx.strokeStyle = i % 2 === 0 ? 'rgba(229, 193, 123, 0.62)' : 'rgba(204, 62, 48, 0.48)';
        ctx.lineWidth = i % 2 === 0 ? 1.15 : 0.8;
        ctx.beginPath();
        ctx.moveTo(Math.cos(a) * (discR * 0.95), Math.sin(a) * (discR * 0.95));
        ctx.lineTo(Math.cos(a) * len, Math.sin(a) * len);
        ctx.stroke();
      }
      ctx.restore();

      const disc = ctx.createRadialGradient(sx - discR * 0.18, sy - discR * 0.18, 1, sx, sy, discR);
      disc.addColorStop(0, '#FFFDF2');
      disc.addColorStop(0.58, '#F2C97D');
      disc.addColorStop(0.88, '#D46B38');
      disc.addColorStop(1, '#A83226');
      ctx.fillStyle = disc;
      ctx.beginPath();
      ctx.arc(sx, sy, discR, 0, Math.PI * 2);
      ctx.fill();
    } else {
      // 银芒飞星: cold jade-silver core with long 4-point astrolabe cross-filaments
      const halo = ctx.createRadialGradient(sx, sy, 0.5, sx, sy, 15);
      halo.addColorStop(0, 'rgba(235, 246, 250, 0.92)');
      halo.addColorStop(0.42, 'rgba(117, 181, 164, 0.42)');
      halo.addColorStop(1, 'rgba(78, 138, 123, 0)');
      ctx.fillStyle = halo;
      ctx.beginPath();
      ctx.arc(sx, sy, 15, 0, Math.PI * 2);
      ctx.fill();

      const spike = 11.5 + Math.sin(timeSec * 5.4 + star.star_index * 2.1) * 2.2;
      const diag = spike * 0.42;
      ctx.strokeStyle = 'rgba(232, 244, 248, 0.92)';
      ctx.lineWidth = 1.05;
      ctx.beginPath();
      ctx.moveTo(sx - spike, sy);
      ctx.lineTo(sx + spike, sy);
      ctx.moveTo(sx, sy - spike);
      ctx.lineTo(sx, sy + spike);
      ctx.stroke();

      ctx.strokeStyle = 'rgba(117, 181, 164, 0.65)';
      ctx.lineWidth = 0.75;
      ctx.beginPath();
      ctx.moveTo(sx - diag, sy - diag);
      ctx.lineTo(sx + diag, sy + diag);
      ctx.moveTo(sx + diag, sy - diag);
      ctx.lineTo(sx - diag, sy + diag);
      ctx.stroke();

      ctx.fillStyle = '#FAF6EE';
      ctx.beginPath();
      ctx.arc(sx, sy, 2.7, 0, Math.PI * 2);
      ctx.fill();
    }

    if (star.eclipsed) {
      ctx.strokeStyle = '#E5C17B';
      ctx.lineWidth = 1.25;
      ctx.setLineDash([3, 3]);
      ctx.beginPath();
      ctx.arc(sx, sy, 16, 0, Math.PI * 2);
      ctx.stroke();
      ctx.setLineDash([]);
    }

    // 飞星不动 · 大凶八卦示警环 (Octagonal cinnabar Bagua warning seal)
    if (star.stationary_omen) {
      this.renderBaguaOmenRing(ctx, sx, sy, timeSec);
    }

    // Classical Chinese celestial body tag
    const starName = STAR_HAN_LABELS[star.star_index] ?? `曜${star.star_index + 1}`;
    const tag = star.stationary_omen ? `${starName} · 大凶` : starName;
    ctx.font = `600 10px ${SERIF_FONT}`;
    ctx.fillStyle = star.stationary_omen ? '#F07563' : '#EFE6D5';
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.fillText(tag, sx + 13, sy - 11);

    ctx.restore();
  }

  private renderBaguaOmenRing(
    ctx: CanvasRenderingContext2D,
    sx: number,
    sy: number,
    timeSec: number,
  ): void {
    const pulse = 0.62 + 0.38 * Math.sin(timeSec * 5.2);
    ctx.save();
    ctx.translate(sx, sy);

    // Outer rotating octagon
    ctx.save();
    ctx.rotate(timeSec * 0.45);
    this.traceOctagon(ctx, 25);
    ctx.strokeStyle = `rgba(204, 62, 48, ${pulse.toFixed(2)})`;
    ctx.lineWidth = 1.4;
    ctx.stroke();

    // Inner counter-octagon with 8 trigram-sector ticks
    this.traceOctagon(ctx, 18.5);
    ctx.strokeStyle = `rgba(229, 193, 123, ${(pulse * 0.72).toFixed(2)})`;
    ctx.lineWidth = 0.9;
    ctx.stroke();

    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * Math.PI * 2 + Math.PI / 8;
      ctx.beginPath();
      ctx.moveTo(Math.cos(a) * 18.5, Math.sin(a) * 18.5);
      ctx.lineTo(Math.cos(a) * 25, Math.sin(a) * 25);
      ctx.strokeStyle = `rgba(204, 62, 48, ${(pulse * 0.85).toFixed(2)})`;
      ctx.stroke();
    }
    ctx.restore();

    ctx.restore();
  }

  private traceOctagon(ctx: CanvasRenderingContext2D, r: number): void {
    ctx.beginPath();
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * Math.PI * 2 + Math.PI / 8;
      const px = Math.cos(a) * r;
      const py = Math.sin(a) * r;
      if (i === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    }
    ctx.closePath();
  }

  private renderSnowOverlay(
    ctx: CanvasRenderingContext2D,
    cx: number,
    cy: number,
    radius: number,
    snowPhase: SkyObservationSnapshot['snow_phase'],
    timeSec: number,
  ): void {
    for (const p of this.snowPool) {
      const py = (p.y + timeSec * p.speed) % 1;
      const px = (p.x + Math.sin(timeSec * 0.8 + p.phase) * 0.016 + 1) % 1;
      const sx = cx - radius + px * radius * 2;
      const sy = cy - radius + py * radius * 2;

      if (snowPhase === 'WATER_SNOW') {
        ctx.fillStyle = 'rgba(239, 230, 213, 0.72)';
        ctx.beginPath();
        ctx.arc(sx, sy, p.size, 0, Math.PI * 2);
        ctx.fill();
      } else if (snowPhase === 'DRY_ICE_SNOW') {
        ctx.fillStyle = 'rgba(26, 22, 20, 0.88)';
        ctx.strokeStyle = 'rgba(173, 158, 138, 0.52)';
        ctx.lineWidth = 0.7;
        ctx.fillRect(sx, sy, p.size * 1.9, p.size * 2.3);
        ctx.strokeRect(sx, sy, p.size * 1.9, p.size * 2.3);
      } else {
        // 淡蓝氧氮云母雪
        const shimmer = 0.5 + 0.5 * Math.sin(timeSec * 3.8 + p.phase * 5);
        ctx.fillStyle = `rgba(138, 208, 232, ${(0.36 + shimmer * 0.48).toFixed(2)})`;
        ctx.save();
        ctx.translate(sx, sy);
        ctx.rotate(timeSec + p.phase);
        ctx.fillRect(-p.size * 1.6, -p.size * 0.55, p.size * 3.2, p.size * 1.1);
        ctx.restore();
      }
    }
  }

  private renderExodusStarArray(
    ctx: CanvasRenderingContext2D,
    cx: number,
    cy: number,
    radius: number,
    timeSec: number,
    shipsCompleted: number,
    ignited: boolean,
  ): void {
    const arrCx = cx;
    const arrCy = cy - radius * 0.25;
    const hw = radius * 0.21;
    const cellSz = (hw * 2) / 30;
    const escortOff = hw + cellSz * 1.45;
    const escortHalf = hw * 0.86;
    const escortStep = (escortHalf * 2) / 25;

    ctx.save();

    if (ignited) {
      const pulse = 0.94 + 0.06 * Math.sin(timeSec * 2.2);
      const skyWash = ctx.createRadialGradient(arrCx, arrCy, hw * 0.2, arrCx, arrCy, radius * 1.18);
      skyWash.addColorStop(0, `rgba(255, 240, 198, ${(0.58 * pulse).toFixed(3)})`);
      skyWash.addColorStop(0.32, `rgba(229, 193, 123, ${(0.34 * pulse).toFixed(3)})`);
      skyWash.addColorStop(1, 'rgba(200, 155, 84, 0)');
      ctx.fillStyle = skyWash;
      ctx.fillRect(cx - radius, cy - radius, radius * 2, radius * 2);
    }

    ctx.strokeStyle = ignited ? 'rgba(255, 236, 186, 0.58)' : 'rgba(200, 155, 84, 0.48)';
    ctx.lineWidth = ignited ? 1.15 : 0.8;
    ctx.strokeRect(
      arrCx - hw - cellSz * 0.48,
      arrCy - hw - cellSz * 0.48,
      (hw + cellSz * 0.48) * 2,
      (hw + cellSz * 0.48) * 2,
    );

    const coreCount = Math.min(900, shipsCompleted);
    for (let slot = 0; slot < coreCount; slot++) {
      const row = Math.floor(slot / 30);
      const col = slot % 30;
      const sx = arrCx - hw + (col + 0.5) * cellSz;
      const sy = arrCy - hw + (row + 0.5) * cellSz;
      const isFrontier = !ignited && slot >= shipsCompleted - 24;
      if (ignited) {
        ctx.fillStyle = 'rgba(255, 248, 224, 0.96)';
        const r = Math.max(1.1, cellSz * 0.44);
        ctx.fillRect(sx - r * 0.5, sy - r * 0.5, r, r);
      } else {
        const pulse = isFrontier ? 0.55 + 0.45 * Math.sin(timeSec * 6 + slot * 0.4) : 0.74;
        ctx.fillStyle = isFrontier
          ? `rgba(229, 193, 123, ${pulse.toFixed(2)})`
          : 'rgba(200, 155, 84, 0.68)';
        const r = Math.max(0.85, cellSz * 0.34);
        ctx.fillRect(sx - r * 0.5, sy - r * 0.5, r, r);
      }
    }

    if (shipsCompleted > 900) {
      const escortCount = Math.min(100, shipsCompleted - 900);
      for (let i = 0; i < escortCount; i++) {
        const side = Math.floor(i / 25);
        const idx = i % 25;
        let sx = arrCx;
        let sy = arrCy;
        if (side === 0) {
          sx = arrCx - escortHalf + (idx + 0.5) * escortStep;
          sy = arrCy - escortOff;
        } else if (side === 1) {
          sx = arrCx + escortOff;
          sy = arrCy - escortHalf + (idx + 0.5) * escortStep;
        } else if (side === 2) {
          sx = arrCx + escortHalf - (idx + 0.5) * escortStep;
          sy = arrCy + escortOff;
        } else {
          sx = arrCx - escortOff;
          sy = arrCy + escortHalf - (idx + 0.5) * escortStep;
        }
        ctx.fillStyle = ignited ? 'rgba(255, 246, 216, 0.96)' : 'rgba(229, 193, 123, 0.78)';
        const r = Math.max(0.9, cellSz * 0.36);
        ctx.fillRect(sx - r * 0.5, sy - r * 0.5, r, r);
      }
    }

    ctx.font = `600 9.5px ${SERIF_FONT}`;
    ctx.fillStyle = ignited ? '#FFF2CC' : 'rgba(229, 193, 123, 0.88)';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'top';
    ctx.fillText(
      ignited ? '千舰星阵已燃 · 千日同辉' : `同步轨道星阵 ${shipsCompleted}/1000`,
      arrCx,
      arrCy + escortOff + cellSz * 1.4,
    );

    ctx.font = `400 8px ${MONO_FONT}`;
    ctx.restore();
  }
}
