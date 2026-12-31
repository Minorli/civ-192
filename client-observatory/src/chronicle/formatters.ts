import type {
  AtmosphericSnowPhase,
  CatastropheKind,
  EraClassification,
  GameProgressionLevel,
} from '../net/protocol.ts';

export function formatCivLabel(civNumber: number): string {
  const padded = String(Math.max(0, Math.floor(civNumber))).padStart(3, '0');
  return `Civ #${padded}`;
}

export function radToDeg(rad: number): number {
  return (rad * 180) / Math.PI;
}

export function formatDeg(rad: number, decimals = 1): string {
  const deg = radToDeg(rad);
  return `${deg.toFixed(decimals)} deg`;
}

export function formatAzimuth(rad: number): string {
  let deg = radToDeg(rad) % 360;
  if (deg < 0) deg += 360;
  return `${deg.toFixed(1).padStart(5, '0')} deg`;
}

export function formatElevation(rad: number): string {
  const deg = radToDeg(rad);
  const sign = deg >= 0 ? '+' : '';
  return `${sign}${deg.toFixed(1)} deg`;
}

export function formatAngularDiameter(rad: number): string {
  const deg = radToDeg(rad);
  if (deg >= 0.1) return `${deg.toFixed(2)} deg`;
  const arcsec = deg * 3600;
  return `${arcsec.toFixed(1)}"`;
}

export function formatTemp(kelvin: number): { k: string; c: string } {
  const celsius = kelvin - 273.15;
  const cSign = celsius >= 0 ? '+' : '';
  return {
    k: `${kelvin.toFixed(1)} K`,
    c: `${cSign}${celsius.toFixed(1)} deg C`,
  };
}

export function formatFlux(wm2: number): string {
  if (wm2 >= 100_000) return `${(wm2 / 1000).toFixed(1)} kW/m^2`;
  return `${wm2.toFixed(1)} W/m^2`;
}

export function formatGravityMag(vec: [number, number, number]): string {
  const mag = Math.hypot(vec[0], vec[1], vec[2]);
  return `${mag.toFixed(3)} m/s^2`;
}

export function formatOmega(omegaRadSec: number): string {
  const abs = Math.abs(omegaRadSec);
  if (abs < 0.001) {
    return `${(omegaRadSec * 1e4).toFixed(2)}e-4`;
  }
  return omegaRadSec.toFixed(4);
}

export function formatProgressionLevel(level: GameProgressionLevel): string {
  switch (level) {
    case 'LEVEL1_COSMIC_STRUCTURE':
      return 'LEVEL 1';
    case 'LEVEL2_MECHANICS_AND_COMPUTATION':
      return 'LEVEL 2';
    case 'PIVOT192_CHAOS_UNSOLVABLE':
      return 'PIVOT #192';
    case 'EXODUS30X30_STAR_ARRAY':
      return 'EXODUS 30x30';
  }
}

export function formatEraLabel(era: EraClassification): string {
  return era === 'STABLE_ERA' ? 'STABLE ERA' : 'CHAOTIC ERA';
}

export function formatCatastrophe(kind: CatastropheKind): string {
  switch (kind) {
    case 'NONE':
      return 'NOMINAL';
    case 'ETERNAL_NIGHT':
      return 'ETERNAL NIGHT';
    case 'GIANT_SUN_INFERNO':
      return 'GIANT SUN INFERNO';
    case 'DUAL_SUN_ZENITH':
      return 'DUAL SUN ZENITH';
    case 'TRI_SOLAR_ZENITH':
      return 'TRI-SOLAR ZENITH';
    case 'TRI_SOLAR_SYZYGY':
      return 'TRI-SOLAR SYZYGY';
    case 'GREAT_RIP':
      return 'GREAT RIP';
  }
}

export function formatSnowPhase(phase: AtmosphericSnowPhase): string {
  switch (phase) {
    case 'NONE':
      return 'CLEAR ATMOSPHERE';
    case 'WATER_SNOW':
      return 'STAGE 1 // WATER CRYSTAL SNOW';
    case 'DRY_ICE_SNOW':
      return 'STAGE 2 // CO2 DRY-ICE SNOW';
    case 'SOLID_OXYGEN_NITROGEN_SNOW':
      return 'STAGE 3 // SOLID O2/N2 MICA SNOW';
  }
}

export function formatPopulation(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(2)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
  return String(Math.floor(n));
}

export function formatTimeCompression(factor: number): string {
  if (factor <= 1.01) return '1.0x REALTIME';
  if (factor >= 1_000_000) return `${(factor / 1_000_000).toFixed(1)}Mx HOURGLASS`;
  if (factor >= 1_000) return `${(factor / 1_000).toFixed(1)}kx HOURGLASS`;
  return `${factor.toFixed(1)}x HOURGLASS`;
}

export function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
