export interface ApiStatusResponse {
  season_id: number;
  epoch_id: number;
  civ_number: number;
  civ_label: string;
  progression_level: string;
  era: string;
  active_catastrophe: string;
  surface_temp_kelvin: number;
  surface_radiative_flux_wm2: number;
  giant_moon_present: boolean;
  watchers_online: number;
  settlements_alive: number;
  sim_time_years: number;
  exodus_ships_completed: number;
  exodus_fleet_ignited: boolean;
  raw: Record<string, unknown>;
}

export interface MonolithRecord {
  id: string;
  numeric_id: number;
  civ_number: number;
  civ_label: string;
  stratum_tier: number;
  title: string;
  inscription: string;
  settlement_id: string;
  coords_lat_deg: number;
  coords_lon_deg: number;
  weathering: number;
  discovered_in_current_epoch: boolean;
  is_cross_season_relic: boolean;
  created_at: string;
}

export interface PioneerRecord {
  player_handle: string;
  title: string;
  civ_number: number;
  civ_label: string;
  milestone: string;
  recorded_at: string;
}

export interface ChronicleEntry {
  epoch_id: number;
  civ_number: number;
  civ_label: string;
  outcome: string;
  catastrophe: string;
  peak_tech_stage: string;
  summary: string;
  sim_time_years: number;
}

export interface ApiChronicleResponse {
  season_id: number;
  chronicles: ChronicleEntry[];
  monoliths: MonolithRecord[];
  pioneers: PioneerRecord[];
  archived_seasons: number;
}

function asObj(value: unknown): Record<string, unknown> | null {
  if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
    return value as Record<string, unknown>;
  }
  return null;
}

function num(v: unknown, fallback = 0): number {
  return typeof v === 'number' && Number.isFinite(v) ? v : fallback;
}

function str(v: unknown, fallback = ''): string {
  return typeof v === 'string' ? v : fallback;
}

function bool(v: unknown, fallback = false): boolean {
  return typeof v === 'boolean' ? v : fallback;
}

export async function fetchServerStatus(): Promise<ApiStatusResponse | null> {
  try {
    const res = await fetch('/api/status', {
      headers: { Accept: 'application/json' },
      cache: 'no-store',
    });
    if (!res.ok) return null;
    const raw = asObj(await res.json());
    if (!raw) return null;
    const sky = asObj(raw.sky) ?? asObj(raw.last_sky) ?? {};
    const civNum = num(raw.civ_number, num(sky.civ_number, 0));
    return {
      season_id: num(raw.season_id, 1),
      epoch_id: num(raw.epoch_id, num(sky.epoch_id, 0)),
      civ_number: civNum,
      civ_label: str(raw.current_civ_label, str(raw.civ_label, `Civ #${String(civNum).padStart(3, '0')}`)),
      progression_level: str(raw.progression_level, 'LEVEL1_COSMIC_STRUCTURE'),
      era: str(raw.era, str(sky.era, 'STABLE_ERA')),
      active_catastrophe: str(raw.active_catastrophe, str(sky.active_catastrophe, 'NONE')),
      surface_temp_kelvin: num(raw.surface_temp_kelvin, num(sky.surface_temp_kelvin, 288.15)),
      surface_radiative_flux_wm2: num(
        raw.surface_radiative_flux_wm2,
        num(sky.surface_radiative_flux_wm2, 1361),
      ),
      giant_moon_present: bool(raw.giant_moon_present, bool(sky.giant_moon_present, false)),
      watchers_online: num(raw.watchers_online, num(raw.connected_clients, 0)),
      settlements_alive: num(raw.settlements_alive, num(raw.active_settlements, 3)),
      sim_time_years: num(raw.sim_time_years, num(sky.sim_time_years, 0)),
      exodus_ships_completed: num(
        raw.exodus_ships_completed,
        num(sky.exodus_ships_completed, 0),
      ),
      exodus_fleet_ignited: bool(
        raw.exodus_fleet_ignited,
        bool(sky.exodus_fleet_ignited, false),
      ),
      raw,
    };
  } catch {
    return null;
  }
}

export async function fetchServerChronicle(): Promise<ApiChronicleResponse | null> {
  try {
    const res = await fetch('/api/chronicle', {
      headers: { Accept: 'application/json' },
      cache: 'no-store',
    });
    if (!res.ok) return null;
    const raw = asObj(await res.json());
    if (!raw) return null;

    const rawChronicles = Array.isArray(raw.chronicles)
      ? raw.chronicles
      : Array.isArray(raw.epochs)
        ? raw.epochs
        : [];
    const chronicles: ChronicleEntry[] = rawChronicles
      .map((item) => asObj(item))
      .filter((item): item is Record<string, unknown> => item !== null)
      .map((c) => {
        const civNum = num(c.civ_number, 0);
        return {
          epoch_id: num(c.epoch_id, 0),
          civ_number: civNum,
          civ_label: str(c.civ_label, `Civ #${String(civNum).padStart(3, '0')}`),
          outcome: str(c.outcome, str(c.event_code, 'RECORDED')),
          catastrophe: str(c.catastrophe, str(c.extinction_cause, 'NONE')),
          peak_tech_stage: str(c.peak_tech_stage, str(c.progression_level, 'LEVEL 1')),
          summary: str(c.summary, str(c.headline, str(c.detail, ''))),
          sim_time_years: num(c.sim_time_years, num(c.duration_years, 0)),
        };
      });

    const rawMonoliths = Array.isArray(raw.monoliths)
      ? raw.monoliths
      : Array.isArray(raw.inscriptions)
        ? raw.inscriptions
        : [];
    const monoliths: MonolithRecord[] = rawMonoliths
      .map((item) => asObj(item))
      .filter((item): item is Record<string, unknown> => item !== null)
      .map((m, idx) => {
        const civNum = num(m.civ_number, num(m.origin_civ_number, 0));
        const parsedId =
          typeof m.monolith_id === 'number' && Number.isFinite(m.monolith_id)
            ? m.monolith_id
            : typeof m.id === 'number' && Number.isFinite(m.id)
              ? m.id
              : Number.parseInt(str(m.id, ''), 10);
        const numericId = Number.isFinite(parsedId) ? parsedId : idx + 1;
        return {
          id: str(m.id, String(numericId)),
          numeric_id: numericId,
          civ_number: civNum,
          civ_label: str(m.civ_label, `Civ #${String(civNum).padStart(3, '0')}`),
          stratum_tier: num(m.stratum_tier, 1),
          title: str(m.title, 'Untitled Stele'),
          inscription: str(m.inscription_payload, str(m.inscription, '')),
          settlement_id: str(m.settlement_id, 'east-basin'),
          coords_lat_deg: num(m.coords_lat_deg, 0),
          coords_lon_deg: num(m.coords_lon_deg, 0),
          weathering: num(m.weathering, 0),
          discovered_in_current_epoch: bool(m.discovered_in_current_epoch, true),
          is_cross_season_relic: bool(m.is_cross_season_relic, false),
          created_at: str(m.created_at, ''),
        };
      });

    const rawPioneers = Array.isArray(raw.pioneers)
      ? raw.pioneers
      : Array.isArray(raw.hall_of_fame)
        ? raw.hall_of_fame
        : [];
    const pioneers: PioneerRecord[] = rawPioneers
      .map((item) => {
        if (typeof item === 'string') {
          return {
            player_handle: item,
            title: 'PIONEER',
            civ_number: 0,
            civ_label: 'Civ #000',
            milestone: 'Recorded in planetary chronicle',
            recorded_at: '',
          };
        }
        const p = asObj(item);
        if (!p) return null;
        const civNum = num(p.civ_number, num(p.first_civ_number, 0));
        return {
          player_handle: str(p.player_handle, str(p.handle, str(p.name, 'Anonymous'))),
          title: str(p.honor_title, str(p.title, str(p.role, 'PIONEER'))),
          civ_number: civNum,
          civ_label: str(p.civ_label, `Civ #${String(civNum).padStart(3, '0')}`),
          milestone: str(
            p.milestone,
            str(p.contribution, str(p.achievement, str(p.event_code, 'Historic Discovery'))),
          ),
          recorded_at: str(p.recorded_at_utc, str(p.recorded_at, str(p.created_at, ''))),
        };
      })
      .filter((item): item is PioneerRecord => item !== null);

    const archived = Array.isArray(raw.archived_seasons)
      ? raw.archived_seasons.length
      : num(raw.archived_seasons, 0);

    return {
      season_id: num(raw.season_id, 1),
      chronicles,
      monoliths,
      pioneers,
      archived_seasons: archived,
    };
  } catch {
    return null;
  }
}
