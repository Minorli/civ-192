import { decode, encode } from '@msgpack/msgpack';

/** Wire protocol version matching `protocol-wire/src/lib.rs::PROTOCOL_VERSION_V1`. */
export const PROTOCOL_VERSION_V1 = 1;

/** Default heartbeat cadence in milliseconds (Lucky / NAT safe). */
export const HEARTBEAT_INTERVAL_MS = 15_000;

/** Canonical synchronous-orbit starship count for the `30 x 30` + escort square star array. */
export const EXODUS_FLEET_TARGET_SHIPS = 1_000;

export type ClientRole = 'SETTLEMENT_OPERATOR' | 'OBSERVATORY_WATCHER';

export type PolarizationState = 'SOLAR_CORONA' | 'FLYING_STAR';

export type EraClassification = 'STABLE_ERA' | 'CHAOTIC_ERA';

export type CatastropheKind =
  | 'NONE'
  | 'ETERNAL_NIGHT'
  | 'GIANT_SUN_INFERNO'
  | 'DUAL_SUN_ZENITH'
  | 'TRI_SOLAR_ZENITH'
  | 'TRI_SOLAR_SYZYGY'
  | 'GREAT_RIP';

export type AtmosphericSnowPhase =
  | 'NONE'
  | 'WATER_SNOW'
  | 'DRY_ICE_SNOW'
  | 'SOLID_OXYGEN_NITROGEN_SNOW';

export type GameProgressionLevel =
  | 'LEVEL1_COSMIC_STRUCTURE'
  | 'LEVEL2_MECHANICS_AND_COMPUTATION'
  | 'PIVOT192_CHAOS_UNSOLVABLE'
  | 'EXODUS30X30_STAR_ARRAY';

export type CivilizationTechEra =
  | 'BONFIRE_GNOMON'
  | 'WARRING_STATES_BRONZE'
  | 'EASTERN_HAN_CELESTIAL_SPHERE'
  | 'STEAM_RAIL_PARALLAX'
  | 'RENAISSANCE_GOTHIC_SPIRE'
  | 'QIN_EMPIRE_HUMAN_COMPUTER'
  | 'MODERN_GLOBAL_NETWORK'
  | 'ATOMIC_INFORMATION_PENDULUM'
  | 'INTERSTELLAR_EXODUS_SHIPYARD';

export interface CalendarForecastSnapshot {
  precision_bits: number;
  horizon_days: number;
  predicted_era: EraClassification;
  predicted_temp_kelvin_curve: number[];
  eclipse_blind_spot_risk: boolean;
  chaos_divergence_index: number;
  generated_sim_time_years: number;
}

export interface StellarOpticalBody {
  star_index: number;
  azimuth_rad: number;
  elevation_rad: number;
  angular_diameter_rad: number;
  apparent_magnitude: number;
  polarization_state: PolarizationState;
  transverse_angular_vel: number;
  eclipsed: boolean;
  stationary_omen: boolean;
}

export interface SkyObservationSnapshot {
  epoch_id: number;
  civ_number: number;
  server_tick: number;
  sim_time_years: number;
  settlement_id: string;
  observer_lat_deg: number;
  observer_lon_deg: number;
  surface_radiative_flux_wm2: number;
  surface_temp_kelvin: number;
  effective_gravity_vec: [number, number, number];
  stars: [StellarOpticalBody, StellarOpticalBody, StellarOpticalBody];
  era: EraClassification;
  active_catastrophe: CatastropheKind;
  snow_phase: AtmosphericSnowPhase;
  giant_moon_present: boolean;
  giant_moon_azimuth_rad: number;
  giant_moon_elevation_rad: number;
  time_compression_factor: number;
  exit_portal_active: boolean;
  exodus_ships_completed: number;
  exodus_fleet_ignited: boolean;
  calendar_forecast: CalendarForecastSnapshot | null;
  discovered_monolith_count: number;
  unexcavated_monolith_count: number;
}

export type LogicGateKind =
  | 'NOT'
  | 'AND'
  | 'OR'
  | 'NAND'
  | 'NOR'
  | 'XOR'
  | 'XNOR'
  | 'TRI_STATE';

export type SignalRef =
  | { src: 'primary_input'; idx: number }
  | { src: 'gate_output'; idx: number }
  | { src: 'const_bit'; idx: number };

export interface LogicGateSpec {
  gate_id: number;
  kind: LogicGateKind;
  inputs: SignalRef[];
  is_output: boolean;
}

export type PerturbationKind =
  | 'IRRIGATION_ALBEDO_SHIFT'
  | 'INDUSTRIAL_THERMAL_EXHAUST'
  | 'DEEP_NUCLEAR_TEST'
  | 'MEGASCALE_MONUMENT_IMPULSE';

export type CommandPayload =
  | {
      cmd: 'DEHYDRATE';
      settlement_id: string;
      population_ratio: number;
    }
  | {
      cmd: 'REHYDRATE';
      settlement_id: string;
      vault_batch_id: string | null;
    }
  | {
      cmd: 'ENGRAVE_MONOLITH';
      settlement_id: string;
      stratum_tier: number;
      title: string;
      inscription_payload: string;
      coords_lat_deg: number;
      coords_lon_deg: number;
    }
  | {
      cmd: 'COMMIT_CIRCUIT';
      settlement_id: string;
      formation_id: string;
      register_width: number;
      primary_inputs: number[];
      gates: LogicGateSpec[];
      eval_cycles: number;
    }
  | {
      cmd: 'MICRO_PERTURBATION';
      settlement_id: string;
      kind: PerturbationKind;
      intensity_tier: number;
    }
  | {
      cmd: 'EXCAVATE_MONOLITH';
      settlement_id: string;
      monolith_id: number;
    }
  | {
      cmd: 'UPGRADE_VAULT';
      settlement_id: string;
    }
  | {
      cmd: 'RUN_EPHEMERIS_FORECAST';
      settlement_id: string;
      precision_bits: number;
    }
  | {
      cmd: 'BUILD_EXODUS_SHIPS';
      settlement_id: string;
      ship_batch: number;
    }
  | {
      cmd: 'IGNITE_EXODUS_FLEET';
      settlement_id: string;
    };

export type ClientFrame =
  | {
      type: 'CLIENT_HELLO';
      protocol_version: number;
      role: ClientRole;
      player_handle: string | null;
      settlement_id: string | null;
      last_known_epoch_id: number | null;
    }
  | {
      type: 'CLIENT_COMMAND';
      client_seq: number;
      idempotency_key: string;
      payload: CommandPayload;
    }
  | {
      type: 'HEARTBEAT';
      client_timestamp_ms: number;
      echo_nonce: number;
    };

export interface SettlementStateSnapshot {
  settlement_id: string;
  continent_name: string;
  civ_number: number;
  civ_label: string;
  latitude_deg: number;
  longitude_deg: number;
  awake_population: number;
  dehydrated_rolls: number;
  vault_capacity: number;
  water_reserves: number;
  food_reserves: number;
  dehydration_window_remaining_secs: number | null;
  vault_fire_risk: number;
  surface_temp_kelvin: number;
  alive: boolean;
  tech_era: CivilizationTechEra;
  active_sage_persona: string;
  vault_depth_tier: number;
  radio_unlocked: boolean;
}

export interface CircuitEvalSummary {
  formation_id: string;
  gate_count: number;
  total_soldiers: number;
  output_bits: number[];
  output_unsigned_value: number;
  soldier_faults_corrected: number;
}

export interface EpochEventNotice {
  epoch_id: number;
  civ_number: number;
  event_code: string;
  headline: string;
  detail: string;
  sim_time_years: number;
}

export type ServerFrame =
  | {
      type: 'SERVER_WELCOME';
      protocol_version: number;
      assigned_role: ClientRole;
      season_id: number;
      epoch_id: number;
      current_civ_label: string;
      epoch_wiped_since_client: boolean;
      wakeup_chronicle_log: string | null;
      progression_level: GameProgressionLevel;
      giant_moon_present: boolean;
      heartbeat_interval_secs: number;
      pioneer_greeting: string | null;
      exodus_ships_completed: number;
      exodus_fleet_ignited: boolean;
    }
  | ({ type: 'SKY_OBSERVATION' } & SkyObservationSnapshot)
  | {
      type: 'SETTLEMENT_UPDATE';
      epoch_id: number;
      settlements: SettlementStateSnapshot[];
    }
  | {
      type: 'COMMAND_ACK';
      client_seq: number;
      accepted: boolean;
      code: string;
      message: string;
      circuit_eval: CircuitEvalSummary | null;
      calendar_forecast: CalendarForecastSnapshot | null;
    }
  | ({ type: 'EPOCH_EVENT' } & EpochEventNotice)
  | {
      type: 'HEARTBEAT_ACK';
      client_timestamp_ms: number;
      server_timestamp_ms: number;
      echo_nonce: number;
    };

/** Encodes a `ClientFrame` into a named MessagePack binary frame (WebSocket Opcode 0x02). */
export function encodeClientFrame(frame: ClientFrame): Uint8Array {
  return encode(frame);
}

function asRecord(value: unknown): Record<string, unknown> | null {
  if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
    return value as Record<string, unknown>;
  }
  return null;
}

function toNum(v: unknown, fallback = 0): number {
  if (typeof v === 'number' && Number.isFinite(v)) return v;
  if (typeof v === 'bigint') return Number(v);
  return fallback;
}

function toStr(v: unknown, fallback = ''): string {
  return typeof v === 'string' ? v : fallback;
}

function toBool(v: unknown, fallback = false): boolean {
  return typeof v === 'boolean' ? v : fallback;
}

function normalizePolarization(raw: unknown): PolarizationState {
  if (raw === 'FLYING_STAR' || raw === 1) return 'FLYING_STAR';
  return 'SOLAR_CORONA';
}

function normalizeSnowPhase(raw: unknown): AtmosphericSnowPhase {
  switch (raw) {
    case 'WATER_SNOW':
    case 'SNOW_WATER_CRYSTAL':
      return 'WATER_SNOW';
    case 'DRY_ICE_SNOW':
    case 'SNOW_CO2_DRY_ICE':
      return 'DRY_ICE_SNOW';
    case 'SOLID_OXYGEN_NITROGEN_SNOW':
    case 'SNOW_SOLID_OXYGEN_NITROGEN':
      return 'SOLID_OXYGEN_NITROGEN_SNOW';
    default:
      return 'NONE';
  }
}

function normalizeCatastrophe(raw: unknown): CatastropheKind {
  switch (raw) {
    case 'ETERNAL_NIGHT':
    case 'GIANT_SUN_INFERNO':
    case 'DUAL_SUN_ZENITH':
    case 'TRI_SOLAR_ZENITH':
    case 'TRI_SOLAR_SYZYGY':
    case 'GREAT_RIP':
      return raw;
    default:
      return 'NONE';
  }
}

function normalizeEra(raw: unknown): EraClassification {
  return raw === 'CHAOTIC_ERA' ? 'CHAOTIC_ERA' : 'STABLE_ERA';
}

function normalizeProgressionLevel(raw: unknown): GameProgressionLevel {
  switch (raw) {
    case 'LEVEL2_MECHANICS_AND_COMPUTATION':
    case 'LEVEL_2_MECHANICS_AND_COMPUTATION':
      return 'LEVEL2_MECHANICS_AND_COMPUTATION';
    case 'PIVOT192_CHAOS_UNSOLVABLE':
    case 'PIVOT_192_CHAOS_UNSOLVABLE':
      return 'PIVOT192_CHAOS_UNSOLVABLE';
    case 'EXODUS30X30_STAR_ARRAY':
    case 'EXODUS_30X30_STAR_ARRAY':
      return 'EXODUS30X30_STAR_ARRAY';
    default:
      return 'LEVEL1_COSMIC_STRUCTURE';
  }
}

function normalizeTechEra(raw: unknown): CivilizationTechEra {
  switch (raw) {
    case 'WARRING_STATES_BRONZE':
    case 'EASTERN_HAN_CELESTIAL_SPHERE':
    case 'STEAM_RAIL_PARALLAX':
    case 'RENAISSANCE_GOTHIC_SPIRE':
    case 'QIN_EMPIRE_HUMAN_COMPUTER':
    case 'MODERN_GLOBAL_NETWORK':
    case 'ATOMIC_INFORMATION_PENDULUM':
    case 'INTERSTELLAR_EXODUS_SHIPYARD':
      return raw;
    default:
      return 'BONFIRE_GNOMON';
  }
}

function normalizeCalendarForecast(raw: unknown): CalendarForecastSnapshot | null {
  const rec = asRecord(raw);
  if (!rec) return null;
  const curveRaw = Array.isArray(rec.predicted_temp_kelvin_curve)
    ? rec.predicted_temp_kelvin_curve
    : [];
  return {
    precision_bits: toNum(rec.precision_bits, 8),
    horizon_days: toNum(rec.horizon_days, 30),
    predicted_era: normalizeEra(rec.predicted_era),
    predicted_temp_kelvin_curve: curveRaw.map((v) => toNum(v, 288.15)),
    eclipse_blind_spot_risk: toBool(rec.eclipse_blind_spot_risk, false),
    chaos_divergence_index: toNum(rec.chaos_divergence_index, 0),
    generated_sim_time_years: toNum(rec.generated_sim_time_years, 0),
  };
}

function normalizeStar(raw: unknown, fallbackIndex: number): StellarOpticalBody {
  const s = asRecord(raw) ?? {};
  return {
    star_index: toNum(s.star_index, fallbackIndex),
    azimuth_rad: toNum(s.azimuth_rad, 0),
    elevation_rad: toNum(s.elevation_rad, 0),
    angular_diameter_rad: Math.max(0, toNum(s.angular_diameter_rad, 0.0001)),
    apparent_magnitude: toNum(s.apparent_magnitude, 0),
    polarization_state: normalizePolarization(s.polarization_state),
    transverse_angular_vel: toNum(s.transverse_angular_vel, 0),
    eclipsed: toBool(s.eclipsed, false),
    stationary_omen: toBool(s.stationary_omen, false),
  };
}

function normalizeSkySnapshot(payload: Record<string, unknown>): SkyObservationSnapshot {
  const rawStars = Array.isArray(payload.stars) ? payload.stars : [];
  const rawGravity = Array.isArray(payload.effective_gravity_vec)
    ? payload.effective_gravity_vec
    : [0, 0, -9.81];

  return {
    epoch_id: toNum(payload.epoch_id, 0),
    civ_number: toNum(payload.civ_number, 0),
    server_tick: toNum(payload.server_tick, 0),
    sim_time_years: toNum(payload.sim_time_years, 0),
    settlement_id: toStr(payload.settlement_id, 'east-basin'),
    observer_lat_deg: toNum(payload.observer_lat_deg, 0),
    observer_lon_deg: toNum(payload.observer_lon_deg, 0),
    surface_radiative_flux_wm2: toNum(payload.surface_radiative_flux_wm2, 0),
    surface_temp_kelvin: toNum(payload.surface_temp_kelvin, 288.15),
    effective_gravity_vec: [
      toNum(rawGravity[0], 0),
      toNum(rawGravity[1], 0),
      toNum(rawGravity[2], -9.81),
    ],
    stars: [
      normalizeStar(rawStars[0], 0),
      normalizeStar(rawStars[1], 1),
      normalizeStar(rawStars[2], 2),
    ],
    era: normalizeEra(payload.era),
    active_catastrophe: normalizeCatastrophe(payload.active_catastrophe),
    snow_phase: normalizeSnowPhase(payload.snow_phase),
    giant_moon_present: toBool(payload.giant_moon_present, false),
    giant_moon_azimuth_rad: toNum(payload.giant_moon_azimuth_rad, 0.8),
    giant_moon_elevation_rad: toNum(payload.giant_moon_elevation_rad, 0.42),
    time_compression_factor: Math.max(1, toNum(payload.time_compression_factor, 1)),
    exit_portal_active: toBool(payload.exit_portal_active, false),
    exodus_ships_completed: Math.max(
      0,
      Math.min(EXODUS_FLEET_TARGET_SHIPS, Math.floor(toNum(payload.exodus_ships_completed, 0))),
    ),
    exodus_fleet_ignited: toBool(payload.exodus_fleet_ignited, false),
    calendar_forecast: normalizeCalendarForecast(payload.calendar_forecast),
    discovered_monolith_count: Math.max(0, Math.floor(toNum(payload.discovered_monolith_count, 0))),
    unexcavated_monolith_count: Math.max(
      0,
      Math.floor(toNum(payload.unexcavated_monolith_count, 0)),
    ),
  };
}

function normalizeEpochEvent(payload: Record<string, unknown>): EpochEventNotice {
  return {
    epoch_id: toNum(payload.epoch_id, 0),
    civ_number: toNum(payload.civ_number, 0),
    event_code: toStr(payload.event_code, 'EPOCH_NOTICE'),
    headline: toStr(payload.headline, 'Historical event recorded'),
    detail: toStr(payload.detail, ''),
    sim_time_years: toNum(payload.sim_time_years, 0),
  };
}

/**
 * Unwraps serde internally-tagged newtype variants which `rmp_serde::to_vec_named`
 * flattens alongside `"type"`, while also tolerating nested object wrappers.
 */
function unwrapNestedPayload(
  obj: Record<string, unknown>,
  requiredFlatKey: string,
  wrapperKeys: string[],
): Record<string, unknown> {
  if (requiredFlatKey in obj) {
    return obj;
  }
  for (const key of wrapperKeys) {
    const candidate = asRecord(obj[key]);
    if (candidate) return candidate;
  }
  return obj;
}

/** Decodes a binary MessagePack frame into a strictly typed `ServerFrame`. */
export function decodeServerFrame(buffer: ArrayBuffer | Uint8Array): ServerFrame | null {
  const bytes = buffer instanceof Uint8Array ? buffer : new Uint8Array(buffer);
  const raw = decode(bytes);
  const obj = asRecord(raw);
  if (!obj) return null;

  const frameType = toStr(obj.type);
  switch (frameType) {
    case 'SERVER_WELCOME':
      return {
        type: 'SERVER_WELCOME',
        protocol_version: toNum(obj.protocol_version, PROTOCOL_VERSION_V1),
        assigned_role:
          obj.assigned_role === 'SETTLEMENT_OPERATOR'
            ? 'SETTLEMENT_OPERATOR'
            : 'OBSERVATORY_WATCHER',
        season_id: toNum(obj.season_id, 1),
        epoch_id: toNum(obj.epoch_id, 0),
        current_civ_label: toStr(obj.current_civ_label, 'Civ #000'),
        epoch_wiped_since_client: toBool(obj.epoch_wiped_since_client, false),
        wakeup_chronicle_log:
          typeof obj.wakeup_chronicle_log === 'string' ? obj.wakeup_chronicle_log : null,
        progression_level: normalizeProgressionLevel(obj.progression_level),
        giant_moon_present: toBool(obj.giant_moon_present, false),
        heartbeat_interval_secs: toNum(obj.heartbeat_interval_secs, 15),
        pioneer_greeting:
          typeof obj.pioneer_greeting === 'string' && obj.pioneer_greeting.length > 0
            ? obj.pioneer_greeting
            : null,
        exodus_ships_completed: Math.max(
          0,
          Math.min(EXODUS_FLEET_TARGET_SHIPS, Math.floor(toNum(obj.exodus_ships_completed, 0))),
        ),
        exodus_fleet_ignited: toBool(obj.exodus_fleet_ignited, false),
      };

    case 'SKY_OBSERVATION': {
      const inner = unwrapNestedPayload(obj, 'stars', ['snapshot', 'data', 'payload', 'value']);
      return {
        type: 'SKY_OBSERVATION',
        ...normalizeSkySnapshot(inner),
      };
    }

    case 'SETTLEMENT_UPDATE': {
      const list = Array.isArray(obj.settlements) ? obj.settlements : [];
      const settlements: SettlementStateSnapshot[] = list
        .map((item) => asRecord(item))
        .filter((item): item is Record<string, unknown> => item !== null)
        .map((s) => ({
          settlement_id: toStr(s.settlement_id, 'unknown'),
          continent_name: toStr(s.continent_name, 'Uncharted'),
          civ_number: toNum(s.civ_number, 0),
          civ_label: toStr(s.civ_label, 'Civ #000'),
          latitude_deg: toNum(s.latitude_deg, 0),
          longitude_deg: toNum(s.longitude_deg, 0),
          awake_population: toNum(s.awake_population, 0),
          dehydrated_rolls: toNum(s.dehydrated_rolls, 0),
          vault_capacity: toNum(s.vault_capacity, 0),
          water_reserves: toNum(s.water_reserves, 0),
          food_reserves: toNum(s.food_reserves, 0),
          dehydration_window_remaining_secs:
            typeof s.dehydration_window_remaining_secs === 'number'
              ? s.dehydration_window_remaining_secs
              : null,
          vault_fire_risk: toNum(s.vault_fire_risk, 0),
          surface_temp_kelvin: toNum(s.surface_temp_kelvin, 288.15),
          alive: toBool(s.alive, true),
          tech_era: normalizeTechEra(s.tech_era),
          active_sage_persona: toStr(s.active_sage_persona, ''),
          vault_depth_tier: Math.max(1, Math.min(9, Math.floor(toNum(s.vault_depth_tier, 3)))),
          radio_unlocked: toBool(s.radio_unlocked, false),
        }));
      return {
        type: 'SETTLEMENT_UPDATE',
        epoch_id: toNum(obj.epoch_id, 0),
        settlements,
      };
    }

    case 'COMMAND_ACK': {
      const evalObj = asRecord(obj.circuit_eval);
      const circuit_eval: CircuitEvalSummary | null = evalObj
        ? {
            formation_id: toStr(evalObj.formation_id, ''),
            gate_count: toNum(evalObj.gate_count, 0),
            total_soldiers: toNum(evalObj.total_soldiers, 0),
            output_bits: Array.isArray(evalObj.output_bits)
              ? evalObj.output_bits.map((b) => toNum(b, 0))
              : [],
            output_unsigned_value: toNum(evalObj.output_unsigned_value, 0),
            soldier_faults_corrected: toNum(evalObj.soldier_faults_corrected, 0),
          }
        : null;
      return {
        type: 'COMMAND_ACK',
        client_seq: toNum(obj.client_seq, 0),
        accepted: toBool(obj.accepted, false),
        code: toStr(obj.code, 'ACK'),
        message: toStr(obj.message, ''),
        circuit_eval,
        calendar_forecast: normalizeCalendarForecast(obj.calendar_forecast),
      };
    }

    case 'EPOCH_EVENT': {
      const inner = unwrapNestedPayload(obj, 'event_code', ['event', 'notice', 'data', 'payload']);
      return {
        type: 'EPOCH_EVENT',
        ...normalizeEpochEvent(inner),
      };
    }

    case 'HEARTBEAT_ACK':
      return {
        type: 'HEARTBEAT_ACK',
        client_timestamp_ms: toNum(obj.client_timestamp_ms, 0),
        server_timestamp_ms: toNum(obj.server_timestamp_ms, 0),
        echo_nonce: toNum(obj.echo_nonce, 0),
      };

    default:
      return null;
  }
}

/** Exact soldier count per Qin-1 human-computer gate (Chapter 18). */
export function gateSoldierCount(kind: LogicGateKind): number {
  return kind === 'NOT' ? 2 : 3;
}

/** Builds the canonical Qin-1 Half-Adder preset (XOR sum + AND carry = 6 soldiers). */
export function buildQin1HalfAdderPreset(
  settlementId: string,
  bitA: 0 | 1,
  bitB: 0 | 1,
): Extract<CommandPayload, { cmd: 'COMMIT_CIRCUIT' }> {
  return {
    cmd: 'COMMIT_CIRCUIT',
    settlement_id: settlementId,
    formation_id: `qin1-half-adder-${bitA}${bitB}`,
    register_width: 2,
    primary_inputs: [bitA, bitB],
    gates: [
      {
        gate_id: 0,
        kind: 'XOR',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: true,
      },
      {
        gate_id: 1,
        kind: 'AND',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: true,
      },
    ],
    eval_cycles: 1,
  };
}

/** Builds the canonical Qin-1 Full-Adder preset (5 gates, 15 soldiers: SUM, CARRY_OUT). */
export function buildQin1FullAdderPreset(
  settlementId: string,
  bitA: 0 | 1,
  bitB: 0 | 1,
  carryIn: 0 | 1,
): Extract<CommandPayload, { cmd: 'COMMIT_CIRCUIT' }> {
  return {
    cmd: 'COMMIT_CIRCUIT',
    settlement_id: settlementId,
    formation_id: `qin1-full-adder-${bitA}${bitB}${carryIn}`,
    register_width: 3,
    primary_inputs: [bitA, bitB, carryIn],
    gates: [
      {
        gate_id: 0,
        kind: 'XOR',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: false,
      },
      {
        gate_id: 1,
        kind: 'AND',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: false,
      },
      {
        gate_id: 2,
        kind: 'XOR',
        inputs: [
          { src: 'gate_output', idx: 0 },
          { src: 'primary_input', idx: 2 },
        ],
        is_output: true,
      },
      {
        gate_id: 3,
        kind: 'AND',
        inputs: [
          { src: 'gate_output', idx: 0 },
          { src: 'primary_input', idx: 2 },
        ],
        is_output: false,
      },
      {
        gate_id: 4,
        kind: 'OR',
        inputs: [
          { src: 'gate_output', idx: 1 },
          { src: 'gate_output', idx: 3 },
        ],
        is_output: true,
      },
    ],
    eval_cycles: 1,
  };
}

/**
 * Generates a gentle, physically plausible offline preview snapshot before `/ws` connects.
 * Strictly switches off the instant authoritative server frames arrive.
 */
export function buildOfflinePreviewSnapshot(timeSec: number): SkyObservationSnapshot {
  const s0Az = (timeSec * 0.14 + 0.9) % (Math.PI * 2);
  const s0El = 0.56 + Math.sin(timeSec * 0.19) * 0.24;

  const s1Az = (timeSec * 0.08 + 2.65) % (Math.PI * 2);
  const s1El = 0.34 + Math.cos(timeSec * 0.13) * 0.28;

  const s2Az = (timeSec * 0.05 + 4.82) % (Math.PI * 2);
  const s2El = 0.62 + Math.sin(timeSec * 0.09 + 1.2) * 0.21;

  // Periodic subtle stationary-omen demonstration on Star 2 while offline.
  const s2Omega = 0.00018 + Math.abs(Math.sin(timeSec * 0.21)) * 0.00085;
  const s2Omen = s2Omega < 0.00024;

  const tempK = 286.4 + Math.sin(s0El) * 14.2;
  const flux = 1120 + Math.max(0, Math.sin(s0El)) * 420;

  return {
    epoch_id: 0,
    civ_number: 0,
    server_tick: Math.floor(timeSec * 5),
    sim_time_years: timeSec * 0.0024,
    settlement_id: 'east-basin',
    observer_lat_deg: 34.26,
    observer_lon_deg: 108.94,
    surface_radiative_flux_wm2: flux,
    surface_temp_kelvin: tempK,
    effective_gravity_vec: [
      Math.sin(timeSec * 0.15) * 0.04,
      Math.cos(timeSec * 0.12) * 0.03,
      -9.81,
    ],
    stars: [
      {
        star_index: 0,
        azimuth_rad: s0Az,
        elevation_rad: s0El,
        angular_diameter_rad: 0.0112 + Math.sin(timeSec * 0.19) * 0.0028,
        apparent_magnitude: -26.8,
        polarization_state: 'SOLAR_CORONA',
        transverse_angular_vel: 0.000074,
        eclipsed: false,
        stationary_omen: false,
      },
      {
        star_index: 1,
        azimuth_rad: s1Az,
        elevation_rad: s1El,
        angular_diameter_rad: 0.00012,
        apparent_magnitude: -8.9,
        polarization_state: 'FLYING_STAR',
        transverse_angular_vel: 0.00094,
        eclipsed: false,
        stationary_omen: false,
      },
      {
        star_index: 2,
        azimuth_rad: s2Az,
        elevation_rad: s2El,
        angular_diameter_rad: 0.0001,
        apparent_magnitude: -7.6,
        polarization_state: 'FLYING_STAR',
        transverse_angular_vel: s2Omega,
        eclipsed: false,
        stationary_omen: s2Omen,
      },
    ],
    era: 'STABLE_ERA',
    active_catastrophe: 'NONE',
    snow_phase: 'NONE',
    giant_moon_present: true,
    giant_moon_azimuth_rad: 5.55,
    giant_moon_elevation_rad: 0.36,
    time_compression_factor: 1.0,
    exit_portal_active: false,
    exodus_ships_completed: 0,
    exodus_fleet_ignited: false,
    calendar_forecast: null,
    discovered_monolith_count: 0,
    unexcavated_monolith_count: 0,
  };
}
