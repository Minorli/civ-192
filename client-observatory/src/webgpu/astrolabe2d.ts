import type { SkyObservationSnapshot } from '../net/protocol.ts';

interface SnowParticle {
  x: number;
  y: number;
  speed: number;
  size: number;
  phase: number;
}

/**
 * High-DPI Canvas2D Polar Stereographic Astrolabe Fallback Renderer.
 * Used automatically when `navigator.gpu` is unavailable (e.g. plain HTTP LAN access)
 * or if WebGPU adapter initialization fails.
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
    this.snowPool = Array.from({ length: 96 }, (_, idx) => ({
      x: ((idx * 73.13) % 100) / 100,
      y: ((idx * 37.91) % 100) / 100,
      speed: 0.03 + ((idx * 17) % 10) * 0.008,
      size: 1.0 + ((idx * 13) % 5) * 0.6,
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
    const radius = Math.min(width, height) * 0.43;

    // Deep obsidian base
    ctx.fillStyle = '#080B12';
    ctx.fillRect(0, 0, width, height);

    // Subtle atmospheric radial gradient driven by temperature and catastrophe
    const tempK = snapshot.surface_temp_kelvin;
    const coldT = Math.max(0, Math.min(1, (220 - tempK) / 165));
    const hotT = Math.max(0, Math.min(1, (tempK - 320) / 360));
    const skyGrad = ctx.createRadialGradient(cx, cy, radius * 0.04, cx, cy, radius);
    if (hotT > 0.2 || snapshot.active_catastrophe === 'GIANT_SUN_INFERNO') {
      skyGrad.addColorStop(0, '#2A100A');
      skyGrad.addColorStop(0.72, '#471B10');
      skyGrad.addColorStop(1, '#7A2E17');
    } else if (coldT > 0.25 || snapshot.active_catastrophe === 'ETERNAL_NIGHT') {
      skyGrad.addColorStop(0, '#04060E');
      skyGrad.addColorStop(0.75, '#091122');
      skyGrad.addColorStop(1, '#12243B');
    } else {
      skyGrad.addColorStop(0, '#070B14');
      skyGrad.addColorStop(0.72, '#0E1524');
      skyGrad.addColorStop(1, '#172336');
    }

    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, Math.PI * 2);
    ctx.clip();

    ctx.fillStyle = skyGrad;
    ctx.fillRect(cx - radius, cy - radius, radius * 2, radius * 2);

    // Giant Moon (post Civ #191 Great Rip)
    if (snapshot.giant_moon_present) {
      const mElNorm = Math.max(0, 1 - Math.max(-0.1, snapshot.giant_moon_elevation_rad) / (Math.PI * 0.5));
      const mx = cx + Math.sin(snapshot.giant_moon_azimuth_rad) * mElNorm * radius;
      const my = cy - Math.cos(snapshot.giant_moon_azimuth_rad) * mElNorm * radius;
      const mr = radius * 0.30;
      const moonGrad = ctx.createLinearGradient(mx - mr, my - mr, mx + mr, my + mr);
      moonGrad.addColorStop(0, 'rgba(216, 224, 236, 0.34)');
      moonGrad.addColorStop(0.55, 'rgba(126, 139, 159, 0.16)');
      moonGrad.addColorStop(1, 'rgba(11, 14, 20, 0)');
      ctx.beginPath();
      ctx.arc(mx, my, mr, 0, Math.PI * 2);
      ctx.fillStyle = moonGrad;
      ctx.fill();
      ctx.strokeStyle = 'rgba(216, 224, 236, 0.25)';
      ctx.lineWidth = 0.8;
      ctx.stroke();
    }

    // Zenith grid rings (30 deg, 60 deg)
    ctx.strokeStyle = 'rgba(37, 46, 63, 0.72)';
    ctx.lineWidth = 1;
    for (const frac of [0.333, 0.667]) {
      ctx.beginPath();
      ctx.arc(cx, cy, radius * frac, 0, Math.PI * 2);
      ctx.stroke();
    }

    // Azimuthal axes
    ctx.beginPath();
    ctx.moveTo(cx - radius, cy);
    ctx.lineTo(cx + radius, cy);
    ctx.moveTo(cx, cy - radius);
    ctx.lineTo(cx, cy + radius);
    ctx.stroke();

    // Subtle background reference stars
    ctx.fillStyle =
      snapshot.active_catastrophe === 'ETERNAL_NIGHT'
        ? 'rgba(220, 234, 250, 0.82)'
        : 'rgba(184, 202, 224, 0.45)';
    for (let i = 0; i < 48; i++) {
      const a = (i * 2.39996) % (Math.PI * 2);
      const r = Math.sqrt((i + 0.5) / 48) * radius * 0.96;
      const sx = cx + Math.cos(a) * r;
      const sy = cy + Math.sin(a) * r;
      const sz = i % 7 === 0 ? 1.5 : 0.9;
      ctx.fillRect(sx, sy, sz, sz);
    }

    // Render all 3 projected stars
    for (const star of snapshot.stars) {
      const elClamped = Math.max(-0.08, star.elevation_rad);
      const rn = Math.min(1.04, Math.max(0, 1 - elClamped / (Math.PI * 0.5)));
      const sx = cx + Math.sin(star.azimuth_rad) * rn * radius;
      const sy = cy - Math.cos(star.azimuth_rad) * rn * radius;
      const below = star.elevation_rad < 0;

      ctx.save();
      ctx.globalAlpha = below ? 0.34 : 1.0;

      if (star.polarization_state === 'SOLAR_CORONA') {
        const discR = Math.max(7, Math.min(26, star.angular_diameter_rad * radius * 1.9 + 7));
        const glow = ctx.createRadialGradient(sx, sy, discR * 0.3, sx, sy, discR * 3.6);
        glow.addColorStop(0, 'rgba(246, 227, 186, 0.95)');
        glow.addColorStop(0.28, 'rgba(196, 154, 91, 0.55)');
        glow.addColorStop(1, 'rgba(196, 154, 91, 0)');
        ctx.fillStyle = glow;
        ctx.beginPath();
        ctx.arc(sx, sy, discR * 3.6, 0, Math.PI * 2);
        ctx.fill();

        const disc = ctx.createRadialGradient(sx - discR * 0.2, sy - discR * 0.2, 1, sx, sy, discR);
        disc.addColorStop(0, '#FFFDF5');
        disc.addColorStop(0.65, '#F0CE8E');
        disc.addColorStop(1, '#C49A5B');
        ctx.fillStyle = disc;
        ctx.beginPath();
        ctx.arc(sx, sy, discR, 0, Math.PI * 2);
        ctx.fill();
      } else {
        // FLYING_STAR pinpoint + 4-point diffraction spikes
        const halo = ctx.createRadialGradient(sx, sy, 0.5, sx, sy, 14);
        halo.addColorStop(0, 'rgba(216, 234, 255, 0.85)');
        halo.addColorStop(1, 'rgba(148, 184, 215, 0)');
        ctx.fillStyle = halo;
        ctx.beginPath();
        ctx.arc(sx, sy, 14, 0, Math.PI * 2);
        ctx.fill();

        ctx.strokeStyle = 'rgba(216, 234, 255, 0.9)';
        ctx.lineWidth = 1;
        const spike = 9 + Math.sin(timeSec * 6 + star.star_index * 2.1) * 2;
        ctx.beginPath();
        ctx.moveTo(sx - spike, sy);
        ctx.lineTo(sx + spike, sy);
        ctx.moveTo(sx, sy - spike);
        ctx.lineTo(sx, sy + spike);
        ctx.stroke();

        ctx.fillStyle = '#E8EEF5';
        ctx.beginPath();
        ctx.arc(sx, sy, 2.6, 0, Math.PI * 2);
        ctx.fill();
      }

      if (star.eclipsed) {
        ctx.strokeStyle = '#C49A5B';
        ctx.lineWidth = 1.2;
        ctx.setLineDash([3, 3]);
        ctx.beginPath();
        ctx.arc(sx, sy, 15, 0, Math.PI * 2);
        ctx.stroke();
        ctx.setLineDash([]);
      }

      if (star.stationary_omen) {
        const pulse = 0.6 + 0.4 * Math.sin(timeSec * 5.2);
        ctx.strokeStyle = `rgba(184, 74, 57, ${pulse.toFixed(2)})`;
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.arc(sx, sy, 18, 0, Math.PI * 2);
        ctx.stroke();

        ctx.setLineDash([4, 4]);
        ctx.beginPath();
        ctx.arc(sx, sy, 26, timeSec * 0.6, timeSec * 0.6 + Math.PI * 2);
        ctx.stroke();
        ctx.setLineDash([]);
      }

      // Label tag
      ctx.font = '600 10px ui-monospace, SFMono-Regular, Menlo, monospace';
      ctx.fillStyle = star.stationary_omen ? '#E06C59' : '#D8E0EC';
      ctx.textAlign = 'left';
      const label = `S${star.star_index}${star.stationary_omen ? ' OMEN' : ''}`;
      ctx.fillText(label, sx + 12, sy - 10);

      ctx.restore();
    }

    // 3-stage freezing snow overlay
    if (snapshot.snow_phase !== 'NONE') {
      for (const p of this.snowPool) {
        const py = (p.y + timeSec * p.speed) % 1;
        const px = (p.x + Math.sin(timeSec * 0.8 + p.phase) * 0.015 + 1) % 1;
        const sx = cx - radius + px * radius * 2;
        const sy = cy - radius + py * radius * 2;
        if (snapshot.snow_phase === 'WATER_SNOW') {
          ctx.fillStyle = 'rgba(216, 224, 236, 0.72)';
          ctx.beginPath();
          ctx.arc(sx, sy, p.size, 0, Math.PI * 2);
          ctx.fill();
        } else if (snapshot.snow_phase === 'DRY_ICE_SNOW') {
          ctx.fillStyle = 'rgba(42, 50, 66, 0.85)';
          ctx.strokeStyle = 'rgba(126, 139, 159, 0.55)';
          ctx.lineWidth = 0.7;
          ctx.fillRect(sx, sy, p.size * 1.9, p.size * 2.4);
          ctx.strokeRect(sx, sy, p.size * 1.9, p.size * 2.4);
        } else {
          // Pale-blue mica flakes of solid oxygen/nitrogen
          const shimmer = 0.5 + 0.5 * Math.sin(timeSec * 3.8 + p.phase * 5);
          ctx.fillStyle = `rgba(116, 196, 248, ${(0.35 + shimmer * 0.45).toFixed(2)})`;
          ctx.save();
          ctx.translate(sx, sy);
          ctx.rotate(timeSec + p.phase);
          ctx.fillRect(-p.size * 1.6, -p.size * 0.55, p.size * 3.2, p.size * 1.1);
          ctx.restore();
        }
      }
    }

    // Red EXIT horizon vignette when exit_portal_active
    if (snapshot.exit_portal_active) {
      const pulse = 0.25 + 0.16 * Math.sin(timeSec * 3.1);
      const exitGrad = ctx.createRadialGradient(cx, cy, radius * 0.65, cx, cy, radius);
      exitGrad.addColorStop(0, 'rgba(184, 74, 57, 0)');
      exitGrad.addColorStop(1, `rgba(184, 74, 57, ${pulse.toFixed(2)})`);
      ctx.fillStyle = exitGrad;
      ctx.fillRect(cx - radius, cy - radius, radius * 2, radius * 2);
    }

    ctx.restore();

    // Brass horizon bezel and ticks
    ctx.strokeStyle = '#8C6A3D';
    ctx.lineWidth = 1.4;
    ctx.beginPath();
    ctx.arc(cx, cy, radius, 0, Math.PI * 2);
    ctx.stroke();

    ctx.strokeStyle = '#252E3F';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.arc(cx, cy, radius + 8, 0, Math.PI * 2);
    ctx.stroke();

    for (let deg = 0; deg < 360; deg += 15) {
      const rad = (deg * Math.PI) / 180;
      const isMajor = deg % 90 === 0;
      const r0 = radius + (isMajor ? -5 : 0);
      const r1 = radius + (isMajor ? 11 : 6);
      ctx.strokeStyle = isMajor ? '#C49A5B' : '#3C485E';
      ctx.lineWidth = isMajor ? 1.4 : 0.9;
      ctx.beginPath();
      ctx.moveTo(cx + Math.sin(rad) * r0, cy - Math.cos(rad) * r0);
      ctx.lineTo(cx + Math.sin(rad) * r1, cy - Math.cos(rad) * r1);
      ctx.stroke();
    }

    // Cardinal labels
    ctx.font = '600 11px ui-monospace, SFMono-Regular, Menlo, monospace';
    ctx.fillStyle = '#C49A5B';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('N', cx, cy - radius - 20);
    ctx.fillText('S', cx, cy + radius + 20);
    ctx.fillText('E', cx + radius + 20, cy);
    ctx.fillText('W', cx - radius - 20, cy);
  }
}
