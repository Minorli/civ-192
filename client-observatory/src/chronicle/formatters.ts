import type {
  AtmosphericSnowPhase,
  CatastropheKind,
  CivilizationTechEra,
  EraClassification,
  GameProgressionLevel,
} from '../net/protocol.ts';

export function formatCivLabel(civNumber: number): string {
  const padded = String(Math.max(0, Math.floor(civNumber))).padStart(3, '0');
  return `第 ${padded} 号文明`;
}

export function formatCivLabelFromRaw(raw: string | number): string {
  if (typeof raw === 'number') {
    return formatCivLabel(raw);
  }
  const trimmed = raw.trim();
  const match = /^Civ\s*#?(\d+)$/i.exec(trimmed);
  if (match) {
    return formatCivLabel(Number(match[1]));
  }
  return trimmed.length > 0 ? trimmed : '第 000 号文明';
}

export function formatSettlementName(settlementId: string): string {
  switch (settlementId.trim().toLowerCase()) {
    case 'east-basin':
      return '东土 · 朝歌王畿';
    case 'west-rift':
      return '西荒 · 裂谷深渊';
    case 'polar-abyss':
      return '北冥 · 极渊寒井';
    default:
      return settlementId;
  }
}

export function formatStarName(starIndex: number): string {
  switch (starIndex) {
    case 0:
      return '天曜壹';
    case 1:
      return '天曜贰';
    case 2:
      return '天曜叁';
    default:
      return `天曜 ${starIndex + 1}`;
  }
}

export function formatChronicleOutcome(outcome: string): string {
  switch (outcome.trim().toUpperCase()) {
    case 'WIPED':
    case 'EXTINCT':
    case 'DESTROYED':
      return '文明覆灭';
    case 'EXODUS':
    case 'EXODUS_LAUNCHED':
    case 'ASCENDED':
      return '三体远征启航';
    case 'SURVIVED':
    case 'ACTIVE':
      return '星火存续';
    case 'RESET':
    case 'ARCHIVED':
      return '宙季封存';
    default:
      return outcome;
  }
}

export function radToDeg(rad: number): number {
  return (rad * 180) / Math.PI;
}

export function formatDeg(rad: number, decimals = 1): string {
  const deg = radToDeg(rad);
  return `${deg.toFixed(decimals)}°`;
}

export function formatAzimuth(rad: number): string {
  let deg = radToDeg(rad) % 360;
  if (deg < 0) deg += 360;
  return `${deg.toFixed(1).padStart(5, '0')}°`;
}

export function formatElevation(rad: number): string {
  const deg = radToDeg(rad);
  const sign = deg >= 0 ? '+' : '';
  return `${sign}${deg.toFixed(1)}°`;
}

export function formatAngularDiameter(rad: number): string {
  const deg = radToDeg(rad);
  if (deg >= 0.1) return `${deg.toFixed(2)}°`;
  const arcsec = deg * 3600;
  return `${arcsec.toFixed(1)}"`;
}

export function formatTemp(kelvin: number): { k: string; c: string } {
  const celsius = kelvin - 273.15;
  const cSign = celsius >= 0 ? '+' : '';
  return {
    k: `${kelvin.toFixed(1)} K`,
    c: `${cSign}${celsius.toFixed(1)} °C`,
  };
}

export function formatFlux(wm2: number): string {
  if (wm2 >= 100_000) return `${(wm2 / 1000).toFixed(1)} kW/m²`;
  return `${wm2.toFixed(1)} W/m²`;
}

export function formatGravityMag(vec: [number, number, number]): string {
  const mag = Math.hypot(vec[0], vec[1], vec[2]);
  return `${mag.toFixed(3)} m/s²`;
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
      return '第一境 · 格物求索';
    case 'LEVEL2_MECHANICS_AND_COMPUTATION':
      return '第二境 · 秦阵算历';
    case 'PIVOT192_CHAOS_UNSOLVABLE':
      return '一九二拐点 · 巨摆证伪';
    case 'EXODUS30X30_STAR_ARRAY':
      return '终章 · 三体远征';
  }
}

export function formatTechEra(era: CivilizationTechEra): string {
  switch (era) {
    case 'BONFIRE_GNOMON':
      return '原始篝火圭表';
    case 'WARRING_STATES_BRONZE':
      return '先秦青铜卦象';
    case 'EASTERN_HAN_CELESTIAL_SPHERE':
      return '东汉墨子浑仪';
    case 'STEAM_RAIL_PARALLAX':
      return '近代蒸汽视差';
    case 'RENAISSANCE_GOTHIC_SPIRE':
      return '中世哥特尖塔';
    case 'QIN_EMPIRE_HUMAN_COMPUTER':
      return '大秦人列算阵';
    case 'MODERN_GLOBAL_NETWORK':
      return '寰球无线电台';
    case 'ATOMIC_INFORMATION_PENDULUM':
      return '原子巨摆超算';
    case 'INTERSTELLAR_EXODUS_SHIPYARD':
      return '同步轨道星坞';
  }
}

export function formatSagePersona(persona: string): string {
  const trimmed = persona.trim();
  return trimmed.length > 0 ? trimmed : '—';
}

export function formatEraLabel(era: EraClassification): string {
  return era === 'STABLE_ERA' ? '恒纪元 · 晷度有序' : '乱纪元 · 阴阳失序';
}

export function formatCatastrophe(kind: CatastropheKind): string {
  switch (kind) {
    case 'NONE':
      return '天象平顺';
    case 'ETERNAL_NIGHT':
      return '永冻长夜';
    case 'GIANT_SUN_INFERNO':
      return '巨日烈焰';
    case 'DUAL_SUN_ZENITH':
      return '双日凌空';
    case 'TRI_SOLAR_ZENITH':
      return '三日凌空';
    case 'TRI_SOLAR_SYZYGY':
      return '三日连珠';
    case 'GREAT_RIP':
      return '洛希大撕裂';
  }
}

export function formatCatastropheText(raw: string): string {
  const key = raw.trim().toUpperCase();
  switch (key) {
    case 'NONE':
    case 'NOMINAL':
      return '天象平顺';
    case 'ETERNAL_NIGHT':
      return '永冻长夜';
    case 'GIANT_SUN_INFERNO':
      return '巨日烈焰';
    case 'DUAL_SUN_ZENITH':
      return '双日凌空';
    case 'TRI_SOLAR_ZENITH':
      return '三日凌空';
    case 'TRI_SOLAR_SYZYGY':
      return '三日连珠';
    case 'GREAT_RIP':
      return '洛希大撕裂';
    default:
      return raw || '天象平顺';
  }
}

export function formatTechEraText(raw: string): string {
  const key = raw.trim().toUpperCase();
  switch (key) {
    case 'BONFIRE_GNOMON':
      return '原始篝火圭表';
    case 'WARRING_STATES_BRONZE':
      return '先秦青铜卦象';
    case 'EASTERN_HAN_CELESTIAL_SPHERE':
      return '东汉墨子浑仪';
    case 'STEAM_RAIL_PARALLAX':
      return '近代蒸汽视差';
    case 'RENAISSANCE_GOTHIC_SPIRE':
      return '中世哥特尖塔';
    case 'QIN_EMPIRE_HUMAN_COMPUTER':
      return '大秦人列算阵';
    case 'MODERN_GLOBAL_NETWORK':
      return '寰球无线电台';
    case 'ATOMIC_INFORMATION_PENDULUM':
      return '原子巨摆超算';
    case 'INTERSTELLAR_EXODUS_SHIPYARD':
      return '同步轨道星坞';
    default:
      return raw || '初始观象';
  }
}

export function formatSnowPhase(phase: AtmosphericSnowPhase): string {
  switch (phase) {
    case 'NONE':
      return '无霜雪';
    case 'WATER_SNOW':
      return '初夜 · 鹅毛瑞雪';
    case 'DRY_ICE_SNOW':
      return '十日 · 凝黑干冰雪';
    case 'SOLID_OXYGEN_NITROGEN_SNOW':
      return '廿日 · 淡蓝氧氮云母雪';
  }
}

export function formatPopulation(n: number): string {
  if (n >= 100_000_000) return `${(n / 100_000_000).toFixed(2)} 亿`;
  if (n >= 10_000) return `${(n / 10_000).toFixed(2)} 万`;
  return String(Math.floor(n));
}

export function formatTimeCompression(factor: number): string {
  if (factor <= 1.01) return '沙漏 · 1.0x 常速';
  if (factor >= 1_000_000) return `沙漏 · ${(factor / 1_000_000).toFixed(1)}Mx 极速`;
  if (factor >= 1_000) return `沙漏 · ${(factor / 1_000).toFixed(1)}kx 疾流`;
  return `沙漏 · ${factor.toFixed(1)}x 加速`;
}

export function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}
