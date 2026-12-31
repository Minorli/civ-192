//! SQLite WAL schema initialization, physical vault thresholds, and codec helpers.

use chrono::{SecondsFormat, Utc};
use protocol_wire::GameProgressionLevel;
use rusqlite::Connection;

use crate::VaultError;

pub const DEFAULT_VAULT_DEPTH_TIER: u8 = 3;

/// Pragmas enforcing WAL durability, strict foreign-key integrity, and safe concurrency.
const PRAGMAS_SQL: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA synchronous = NORMAL;
PRAGMA busy_timeout = 5000;
"#;

/// Canonical schema for the Shared Heritage Vault (`universe.db`).
const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS universe_checkpoint (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    season_id INTEGER NOT NULL DEFAULT 1,
    epoch_id INTEGER NOT NULL DEFAULT 0,
    global_civ_counter INTEGER NOT NULL DEFAULT 0,
    progression_level TEXT NOT NULL DEFAULT 'LEVEL1_COSMIC_STRUCTURE',
    giant_moon_present INTEGER NOT NULL DEFAULT 0,
    species_memory_baseline REAL NOT NULL DEFAULT 0.0
        CHECK (species_memory_baseline >= 0.0 AND species_memory_baseline <= 1.0),
    phase_space_blob_json TEXT,
    exodus_ships_completed INTEGER NOT NULL DEFAULT 0,
    exodus_fleet_ignited INTEGER NOT NULL DEFAULT 0,
    updated_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS deep_crust_monoliths (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    season_id INTEGER NOT NULL,
    origin_civ_number INTEGER NOT NULL,
    settlement_id TEXT NOT NULL,
    stratum_tier INTEGER NOT NULL CHECK (stratum_tier BETWEEN 1 AND 9),
    title TEXT NOT NULL,
    inscription_payload TEXT NOT NULL,
    coords_lat_deg REAL NOT NULL,
    coords_lon_deg REAL NOT NULL,
    weathering_integrity REAL NOT NULL DEFAULT 1.0
        CHECK (weathering_integrity >= 0.0 AND weathering_integrity <= 1.0),
    discovered_in_current_epoch INTEGER NOT NULL DEFAULT 1,
    is_cross_season_relic INTEGER NOT NULL DEFAULT 0,
    created_at_utc TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_monoliths_season
    ON deep_crust_monoliths (season_id, stratum_tier, id);

CREATE TABLE IF NOT EXISTS subterranean_vaults (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    season_id INTEGER NOT NULL,
    settlement_id TEXT NOT NULL,
    vault_depth_tier INTEGER NOT NULL DEFAULT 3 CHECK (vault_depth_tier BETWEEN 1 AND 9),
    structural_integrity REAL NOT NULL DEFAULT 1.0
        CHECK (structural_integrity >= 0.0 AND structural_integrity <= 1.0),
    max_temp_kelvin REAL NOT NULL,
    max_roche_ratio REAL NOT NULL,
    survived INTEGER NOT NULL DEFAULT 1,
    created_at_utc TEXT NOT NULL,
    updated_at_utc TEXT NOT NULL,
    UNIQUE (season_id, settlement_id)
);

CREATE TABLE IF NOT EXISTS offline_player_rolls (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    player_handle TEXT NOT NULL,
    season_id INTEGER NOT NULL,
    settlement_id TEXT NOT NULL,
    vault_id INTEGER NOT NULL REFERENCES subterranean_vaults(id) ON DELETE CASCADE,
    dehydrated_at_civ INTEGER NOT NULL,
    dehydrated_sim_years REAL NOT NULL,
    vault_depth_tier INTEGER NOT NULL DEFAULT 3 CHECK (vault_depth_tier BETWEEN 1 AND 9),
    survived INTEGER NOT NULL DEFAULT 1,
    stored_at_utc TEXT NOT NULL,
    UNIQUE (season_id, player_handle)
);

CREATE INDEX IF NOT EXISTS idx_offline_rolls_vault
    ON offline_player_rolls (vault_id);

CREATE TABLE IF NOT EXISTS chronicle_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    season_id INTEGER NOT NULL,
    epoch_id INTEGER NOT NULL,
    civ_number INTEGER NOT NULL,
    event_code TEXT NOT NULL,
    headline TEXT NOT NULL,
    detail TEXT NOT NULL,
    sim_time_years REAL NOT NULL,
    recorded_at_utc TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_chronicles_season_civ
    ON chronicle_events (season_id, civ_number, id);

CREATE TABLE IF NOT EXISTS archived_seasons (
    season_id INTEGER PRIMARY KEY,
    max_civ_number INTEGER NOT NULL,
    highest_level TEXT NOT NULL,
    archive_file TEXT NOT NULL,
    archived_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS pioneer_hall_of_fame (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    season_id INTEGER NOT NULL,
    player_handle TEXT NOT NULL,
    honor_title TEXT NOT NULL,
    achievement_code TEXT NOT NULL,
    origin_civ_number INTEGER NOT NULL,
    contributions_count INTEGER NOT NULL DEFAULT 1,
    recorded_at_utc TEXT NOT NULL,
    UNIQUE (season_id, player_handle)
);

CREATE INDEX IF NOT EXISTS idx_pioneers_season
    ON pioneer_hall_of_fame (season_id, contributions_count DESC, origin_civ_number ASC, id ASC);
"#;

/// Non-destructive idempotent migrations upgrading v0.1.0 databases to v0.2.0.
fn migrate_universe_checkpoint(conn: &Connection) -> Result<(), VaultError> {
    let existing_columns: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(universe_checkpoint)")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
        rows.collect::<Result<Vec<_>, _>>()?
    };

    if !existing_columns
        .iter()
        .any(|col| col == "exodus_ships_completed")
    {
        conn.execute(
            "ALTER TABLE universe_checkpoint
             ADD COLUMN exodus_ships_completed INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }

    if !existing_columns
        .iter()
        .any(|col| col == "exodus_fleet_ignited")
    {
        conn.execute(
            "ALTER TABLE universe_checkpoint
             ADD COLUMN exodus_fleet_ignited INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }

    Ok(())
}

pub fn init_database(conn: &Connection) -> Result<(), VaultError> {
    conn.execute_batch(PRAGMAS_SQL)?;
    conn.execute_batch(SCHEMA_SQL)?;
    migrate_universe_checkpoint(conn)?;

    let now = now_utc_rfc3339();
    conn.execute(
        "INSERT OR IGNORE INTO universe_checkpoint (
            id, season_id, epoch_id, global_civ_counter, progression_level,
            giant_moon_present, species_memory_baseline, phase_space_blob_json,
            exodus_ships_completed, exodus_fleet_ignited, updated_at_utc
        ) VALUES (1, 1, 0, 0, ?1, 0, 0.0, NULL, 0, 0, ?2)",
        rusqlite::params![
            progression_level_to_str(GameProgressionLevel::Level1CosmicStructure),
            now
        ],
    )?;

    Ok(())
}

pub fn now_utc_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub fn progression_level_to_str(level: GameProgressionLevel) -> &'static str {
    match level {
        GameProgressionLevel::Level1CosmicStructure => "LEVEL1_COSMIC_STRUCTURE",
        GameProgressionLevel::Level2MechanicsAndComputation => "LEVEL2_MECHANICS_AND_COMPUTATION",
        GameProgressionLevel::Pivot192ChaosUnsolvable => "PIVOT192_CHAOS_UNSOLVABLE",
        GameProgressionLevel::Exodus30x30StarArray => "EXODUS30X30_STAR_ARRAY",
    }
}

pub fn progression_level_from_str(raw: &str) -> Result<GameProgressionLevel, VaultError> {
    match raw {
        "LEVEL1_COSMIC_STRUCTURE" => Ok(GameProgressionLevel::Level1CosmicStructure),
        "LEVEL2_MECHANICS_AND_COMPUTATION" => {
            Ok(GameProgressionLevel::Level2MechanicsAndComputation)
        }
        "PIVOT192_CHAOS_UNSOLVABLE" => Ok(GameProgressionLevel::Pivot192ChaosUnsolvable),
        "EXODUS30X30_STAR_ARRAY" => Ok(GameProgressionLevel::Exodus30x30StarArray),
        other => Err(VaultError::InvalidState(format!(
            "unknown progression_level value: {other}"
        ))),
    }
}

/// Physical thermal and tidal survival ratings for a subterranean dry vault tier (1..=9).
pub fn vault_thresholds_for_tier(depth_tier: u8) -> (f32, f32) {
    match depth_tier {
        1 => (650.0, 0.55),
        2 => (1250.0, 0.85),
        3 => (2200.0, 1.20),
        4 => (3200.0, 1.50),
        5 => (4100.0, 1.75),
        6 => (4900.0, 1.95),
        7 => (5600.0, 2.15),
        8 => (6200.0, 2.35),
        _ => (6800.0, 2.55),
    }
}

pub fn u64_to_i64(value: u64, field: &'static str) -> Result<i64, VaultError> {
    i64::try_from(value).map_err(|_| {
        VaultError::InvalidState(format!("integer overflow storing {field}: {value}"))
    })
}

pub fn i64_to_u64(value: i64, field: &'static str) -> Result<u64, VaultError> {
    u64::try_from(value).map_err(|_| {
        VaultError::InvalidState(format!("negative integer loaded for {field}: {value}"))
    })
}

/// Formats an unsigned integer with ASCII comma thousands separators (e.g. `384,200`).
pub fn format_thousands(n: u64) -> String {
    let digits = n.to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Computes remaining monolith integrity after an epoch-ending thermal/tidal catastrophe.
///
/// Shallow strata (`stratum_tier == 1`) absorb severe surface ablation and tidal fracturing,
/// while deep granite/titanium vaults (`stratum_tier >= 3`) retain near-complete fidelity.
pub fn weathered_integrity(
    current_integrity: f32,
    stratum_tier: u8,
    is_cross_season_relic: bool,
    peak_temp_kelvin: f32,
    peak_roche_ratio: f32,
) -> f32 {
    let heat_excess = ((peak_temp_kelvin - 373.15).max(0.0) / 1000.0).clamp(0.0, 4.0);
    let tidal_excess = ((peak_roche_ratio - 0.35).max(0.0)).clamp(0.0, 2.0);
    let hazard = 0.65 * heat_excess + 0.85 * tidal_excess;

    let loss = match stratum_tier {
        1 => (0.18 + 0.42 * hazard).clamp(0.05, 0.92),
        2 => (0.06 + 0.16 * hazard).clamp(0.01, 0.45),
        3..=6 => ((0.015 * hazard) / (stratum_tier as f32 - 1.0)).clamp(0.0, 0.06),
        _ => (0.002 * hazard).clamp(0.0, 0.02),
    };

    let next = (current_integrity - loss).clamp(0.0, 1.0);
    if is_cross_season_relic {
        next.max(0.90)
    } else {
        next
    }
}

/// Monotonically advances the species inherited-memory baseline asymptotically toward `1.0`.
///
/// Guarantees a positive instinct gain even when `Civ #000` suffers an instantaneous wipe
/// with zero monoliths and negligible survival duration.
pub fn advance_species_memory_baseline(
    current_baseline: f32,
    peak_temp_kelvin: f32,
    survival_years: f64,
) -> f32 {
    let b = (current_baseline as f64).clamp(0.0, 0.999_999);
    let years = survival_years.max(0.0);
    let duration_bonus = 0.008 + 0.045 * (years / (years + 50.0));
    let severity_factor = 1.0 + 0.15 * ((peak_temp_kelvin.max(0.0) / 1000.0).min(2.0) as f64);
    let gain = (duration_bonus * severity_factor).clamp(0.005, 0.12);
    let mut next = (b + (1.0 - b) * gain).clamp(b, 0.999_999) as f32;
    if next <= current_baseline && current_baseline < 0.999_9 {
        next = (current_baseline + 0.000_1).min(0.999_999);
    }
    next
}
