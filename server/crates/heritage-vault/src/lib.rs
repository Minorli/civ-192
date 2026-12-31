//! SQLite Shared Heritage Vault, server-private 512-bit phase-space persistence,
//! and strict dual-track `Epoch Wipe` vs `Universe RESET` engine for `civ-192`.

mod schema;

use std::fs;
use std::path::{Path, PathBuf};

use protocol_wire::{
    format_civ_label, EpochEventNotice, GameProgressionLevel, EXODUS_FLEET_TARGET_SHIPS,
};
use rand::rngs::OsRng;
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::schema::{
    advance_species_memory_baseline, format_thousands, i64_to_u64, init_database, now_utc_rfc3339,
    progression_level_from_str, progression_level_to_str, u64_to_i64, vault_thresholds_for_tier,
    weathered_integrity, DEFAULT_VAULT_DEPTH_TIER,
};

const TRISOLARAN_HOURS_PER_YEAR: f64 = 8_760.0;
const RELIC_SETTLEMENT_ID: &str = "deep-core-archive";
const MAX_WAKEUP_CHRONICLE_EVENTS: usize = 8;

#[derive(Debug, Error)]
pub enum VaultError {
    #[error("sqlite storage error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("filesystem io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("admin universe reset requires --hard confirmation flag")]
    HardFlagRequired,
    #[error("invalid stratum tier {0} (expected 1..=9)")]
    InvalidStratumTier(u8),
    #[error("invalid seed hex string: {0}")]
    InvalidSeedHex(String),
    #[error("invalid persisted vault state: {0}")]
    InvalidState(String),
}

/// Layer 1 deep-crust monolith record shared across civilizations within a season.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonolithRecord {
    pub id: i64,
    pub season_id: u64,
    pub origin_civ_number: u64,
    pub settlement_id: String,
    pub stratum_tier: u8,
    pub title: String,
    pub inscription_payload: String,
    pub coords_lat_deg: f32,
    pub coords_lon_deg: f32,
    pub weathering_integrity: f32,
    pub discovered_in_current_epoch: bool,
    pub is_cross_season_relic: bool,
    pub created_at_utc: String,
}

/// Public historical chronicle entry (never contains private phase-space vectors).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleRecord {
    pub id: i64,
    pub season_id: u64,
    pub epoch_id: u64,
    pub civ_number: u64,
    pub event_code: String,
    pub headline: String,
    pub detail: String,
    pub sim_time_years: f64,
    pub recorded_at_utc: String,
}

/// Museum archive index entry recorded when an admin `UNIVERSE RESET` completes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivedSeasonSummary {
    pub season_id: u64,
    pub max_civ_number: u64,
    pub highest_level: String,
    pub archive_file: String,
    pub archived_at_utc: String,
}

/// Cross-generation pioneer honor record persisted in `pioneer_hall_of_fame`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PioneerRecord {
    pub player_handle: String,
    pub honor_title: String,
    pub achievement_code: String,
    pub origin_civ_number: u64,
    pub contributions_count: u64,
    pub recorded_at_utc: String,
}

/// Authoritative server-side singleton checkpoint.
///
/// `phase_space_blob_json` is strictly server-private and must never be serialized
/// into public HTTP chronicle endpoints or WebSocket downlink frames.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniverseCheckpoint {
    pub season_id: u64,
    pub epoch_id: u64,
    pub global_civ_counter: u64,
    pub progression_level: GameProgressionLevel,
    pub giant_moon_present: bool,
    pub species_memory_baseline: f32,
    pub phase_space_blob_json: Option<String>,
    #[serde(default)]
    pub exodus_ships_completed: u16,
    #[serde(default)]
    pub exodus_fleet_ignited: bool,
}

/// Parameters controlling `civ192-server admin reset`.
#[derive(Debug, Clone)]
pub struct ResetOptions {
    pub hard: bool,
    pub seed_hex: Option<String>,
    pub keep_relic: bool,
    pub archive_dir: PathBuf,
}

/// Structured audit report returned after executing an admin `UNIVERSE RESET`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResetReport {
    pub previous_season_id: u64,
    pub new_season_id: u64,
    pub archived_chronicle_path: String,
    pub relic_preserved: bool,
    pub new_civ_label: String,
    pub seed_mode: String,
}

/// Public JSON archive envelope written to `chronicle-season-<K>.json`.
/// Strictly omits server-private 512-bit phase-space vectors.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SeasonArchiveDocument {
    pub season_id: u64,
    pub max_civ_number: u64,
    pub highest_level: String,
    pub final_epoch_id: u64,
    pub final_species_memory_baseline: f32,
    pub giant_moon_formed: bool,
    #[serde(default)]
    pub exodus_ships_completed: u16,
    #[serde(default)]
    pub exodus_fleet_ignited: bool,
    pub archived_at_utc: String,
    pub chronicle_events: Vec<ChronicleRecord>,
    pub monoliths: Vec<MonolithRecord>,
    #[serde(default)]
    pub pioneers: Vec<PioneerRecord>,
}

/// SQLite WAL-backed persistence engine for the three-layer Shared Heritage Vault.
pub struct HeritageVault {
    conn: Connection,
}

impl HeritageVault {
    /// Opens (or initializes) a persistent SQLite WAL database at `db_path`.
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self, VaultError> {
        let path = db_path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        init_database(&conn)?;
        Ok(Self { conn })
    }

    /// Opens an ephemeral in-memory SQLite database initialized with the full schema.
    pub fn open_in_memory() -> Result<Self, VaultError> {
        let conn = Connection::open_in_memory()?;
        init_database(&conn)?;
        Ok(Self { conn })
    }

    /// Loads the authoritative singleton checkpoint.
    pub fn load_checkpoint(&self) -> Result<UniverseCheckpoint, VaultError> {
        let row = self.conn.query_row(
            "SELECT season_id, epoch_id, global_civ_counter, progression_level,
                    giant_moon_present, species_memory_baseline, phase_space_blob_json,
                    exodus_ships_completed, exodus_fleet_ignited
             FROM universe_checkpoint
             WHERE id = 1",
            [],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, f64>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, i64>(8)?,
                ))
            },
        )?;

        let exodus_ships_completed = i64_to_u64(row.7, "exodus_ships_completed")?
            .min(u64::from(EXODUS_FLEET_TARGET_SHIPS)) as u16;

        Ok(UniverseCheckpoint {
            season_id: i64_to_u64(row.0, "season_id")?,
            epoch_id: i64_to_u64(row.1, "epoch_id")?,
            global_civ_counter: i64_to_u64(row.2, "global_civ_counter")?,
            progression_level: progression_level_from_str(&row.3)?,
            giant_moon_present: row.4 != 0,
            species_memory_baseline: (row.5 as f32).clamp(0.0, 1.0),
            phase_space_blob_json: row.6,
            exodus_ships_completed,
            exodus_fleet_ignited: row.8 != 0,
        })
    }

    /// Persists updates to the singleton checkpoint.
    pub fn save_checkpoint(&self, cp: &UniverseCheckpoint) -> Result<(), VaultError> {
        if !cp.species_memory_baseline.is_finite()
            || !(0.0..=1.0).contains(&cp.species_memory_baseline)
        {
            return Err(VaultError::InvalidState(format!(
                "species_memory_baseline out of [0.0, 1.0]: {}",
                cp.species_memory_baseline
            )));
        }

        let clamped_ships = cp.exodus_ships_completed.min(EXODUS_FLEET_TARGET_SHIPS);
        let now = now_utc_rfc3339();
        self.conn.execute(
            "UPDATE universe_checkpoint
             SET season_id = ?1,
                 epoch_id = ?2,
                 global_civ_counter = ?3,
                 progression_level = ?4,
                 giant_moon_present = ?5,
                 species_memory_baseline = ?6,
                 phase_space_blob_json = ?7,
                 exodus_ships_completed = ?8,
                 exodus_fleet_ignited = ?9,
                 updated_at_utc = ?10
             WHERE id = 1",
            params![
                u64_to_i64(cp.season_id, "season_id")?,
                u64_to_i64(cp.epoch_id, "epoch_id")?,
                u64_to_i64(cp.global_civ_counter, "global_civ_counter")?,
                progression_level_to_str(cp.progression_level),
                i64::from(cp.giant_moon_present),
                cp.species_memory_baseline as f64,
                cp.phase_space_blob_json.as_deref(),
                i64::from(clamped_ships),
                i64::from(cp.exodus_fleet_ignited),
                now,
            ],
        )?;
        Ok(())
    }

    /// Persists synchronous-orbit shipyard completion and fleet ignition state immediately.
    pub fn save_exodus_progress(
        &self,
        ships_completed: u16,
        fleet_ignited: bool,
    ) -> Result<(), VaultError> {
        let clamped_ships = ships_completed.min(EXODUS_FLEET_TARGET_SHIPS);
        let now = now_utc_rfc3339();
        self.conn.execute(
            "UPDATE universe_checkpoint
             SET exodus_ships_completed = ?1,
                 exodus_fleet_ignited = ?2,
                 updated_at_utc = ?3
             WHERE id = 1",
            params![i64::from(clamped_ships), i64::from(fleet_ignited), now],
        )?;
        Ok(())
    }

    /// Engraves a Layer-1 deep-crust monolith into the planetary record.
    #[allow(clippy::too_many_arguments)]
    pub fn engrave_monolith(
        &self,
        season_id: u64,
        origin_civ: u64,
        settlement_id: &str,
        stratum_tier: u8,
        title: &str,
        payload: &str,
        lat: f32,
        lon: f32,
    ) -> Result<MonolithRecord, VaultError> {
        if !(1..=9).contains(&stratum_tier) {
            return Err(VaultError::InvalidStratumTier(stratum_tier));
        }
        if !lat.is_finite() || !lon.is_finite() {
            return Err(VaultError::InvalidState(
                "monolith coordinates must be finite".to_string(),
            ));
        }

        let clamped_lat = lat.clamp(-90.0, 90.0);
        let clamped_lon = lon.clamp(-180.0, 180.0);
        let now = now_utc_rfc3339();
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let origin_i64 = u64_to_i64(origin_civ, "origin_civ_number")?;

        self.conn.execute(
            "INSERT INTO deep_crust_monoliths (
                season_id, origin_civ_number, settlement_id, stratum_tier,
                title, inscription_payload, coords_lat_deg, coords_lon_deg,
                weathering_integrity, discovered_in_current_epoch, is_cross_season_relic,
                created_at_utc
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 1.0, 1, 0, ?9)",
            params![
                season_i64,
                origin_i64,
                settlement_id,
                i64::from(stratum_tier),
                title,
                payload,
                clamped_lat as f64,
                clamped_lon as f64,
                now,
            ],
        )?;

        let id = self.conn.last_insert_rowid();
        Ok(MonolithRecord {
            id,
            season_id,
            origin_civ_number: origin_civ,
            settlement_id: settlement_id.to_string(),
            stratum_tier,
            title: title.to_string(),
            inscription_payload: payload.to_string(),
            coords_lat_deg: clamped_lat,
            coords_lon_deg: clamped_lon,
            weathering_integrity: 1.0,
            discovered_in_current_epoch: true,
            is_cross_season_relic: false,
            created_at_utc: now,
        })
    }

    /// Marks an unexcavated monolith as discovered in the current epoch.
    ///
    /// Returns `Ok(true)` if the monolith transitioned from undiscovered to discovered,
    /// or `Ok(false)` if it did not exist or was already discovered.
    pub fn excavate_monolith(&self, monolith_id: i64) -> Result<bool, VaultError> {
        let changed = self.conn.execute(
            "UPDATE deep_crust_monoliths
             SET discovered_in_current_epoch = 1
             WHERE id = ?1 AND discovered_in_current_epoch = 0",
            params![monolith_id],
        )?;
        Ok(changed > 0)
    }

    /// Counts surviving monoliths (`weathering_integrity > 0.0`) split by discovery status.
    ///
    /// Returns `(discovered_count, unexcavated_count)` for `season_id`.
    pub fn count_monoliths_by_discovery(&self, season_id: u64) -> Result<(u32, u32), VaultError> {
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let (discovered, unexcavated): (i64, i64) = self.conn.query_row(
            "SELECT
                 COALESCE(SUM(CASE WHEN discovered_in_current_epoch != 0 THEN 1 ELSE 0 END), 0),
                 COALESCE(SUM(CASE WHEN discovered_in_current_epoch = 0 THEN 1 ELSE 0 END), 0)
             FROM deep_crust_monoliths
             WHERE season_id = ?1 AND weathering_integrity > 0.0",
            params![season_i64],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok((
            u32::try_from(discovered.max(0)).unwrap_or(u32::MAX),
            u32::try_from(unexcavated.max(0)).unwrap_or(u32::MAX),
        ))
    }

    /// Records or increments a pioneer achievement in the season Hall of Fame.
    ///
    /// Blank or whitespace-only handles are ignored. Existing pioneers retain their
    /// `origin_civ_number` while incrementing `contributions_count` and updating their
    /// latest `honor_title` and `achievement_code`.
    pub fn record_pioneer_achievement(
        &self,
        season_id: u64,
        player_handle: &str,
        honor_title: &str,
        achievement_code: &str,
        origin_civ: u64,
    ) -> Result<(), VaultError> {
        let handle = player_handle.trim();
        if handle.is_empty() {
            return Ok(());
        }
        let now = now_utc_rfc3339();
        self.conn.execute(
            "INSERT INTO pioneer_hall_of_fame (
                season_id, player_handle, honor_title, achievement_code,
                origin_civ_number, contributions_count, recorded_at_utc
            ) VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6)
            ON CONFLICT(season_id, player_handle) DO UPDATE SET
                honor_title = excluded.honor_title,
                achievement_code = excluded.achievement_code,
                contributions_count = pioneer_hall_of_fame.contributions_count + 1,
                recorded_at_utc = excluded.recorded_at_utc",
            params![
                u64_to_i64(season_id, "season_id")?,
                handle,
                honor_title.trim(),
                achievement_code.trim(),
                u64_to_i64(origin_civ, "origin_civ_number")?,
                now,
            ],
        )?;
        Ok(())
    }

    /// Looks up a returning pioneer in `pioneer_hall_of_fame` and formats a canonical
    /// cross-generation greeting for `current_civ`.
    pub fn lookup_pioneer_greeting(
        &self,
        season_id: u64,
        player_handle: &str,
        current_civ: u64,
    ) -> Result<Option<String>, VaultError> {
        let handle = player_handle.trim();
        if handle.is_empty() {
            return Ok(None);
        }
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let row_opt = self
            .conn
            .query_row(
                "SELECT honor_title, origin_civ_number, contributions_count
                 FROM pioneer_hall_of_fame
                 WHERE season_id = ?1 AND player_handle = ?2",
                params![season_i64, handle],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                },
            )
            .optional()?;

        let Some((honor_title, origin_i64, count_i64)) = row_opt else {
            return Ok(None);
        };

        let origin = i64_to_u64(origin_i64, "origin_civ_number")?;
        let count = i64_to_u64(count_i64, "contributions_count")?;
        Ok(Some(format!(
            "文明史册铭记着先驱「{handle}」（自 Civ #{origin:03} 起累计立下 {count} 项功勋 · {honor_title}），Civ #{current_civ:03} 观星院向你致敬。"
        )))
    }

    /// Lists all pioneer honor records for `season_id` ordered by contribution count descending.
    pub fn list_pioneers(&self, season_id: u64) -> Result<Vec<PioneerRecord>, VaultError> {
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let mut stmt = self.conn.prepare(
            "SELECT player_handle, honor_title, achievement_code,
                    origin_civ_number, contributions_count, recorded_at_utc
             FROM pioneer_hall_of_fame
             WHERE season_id = ?1
             ORDER BY contributions_count DESC, origin_civ_number ASC, id ASC",
        )?;

        let rows = stmt.query_map(params![season_i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?;

        let mut records = Vec::new();
        for row in rows {
            let row = row?;
            records.push(PioneerRecord {
                player_handle: row.0,
                honor_title: row.1,
                achievement_code: row.2,
                origin_civ_number: i64_to_u64(row.3, "origin_civ_number")?,
                contributions_count: i64_to_u64(row.4, "contributions_count")?,
                recorded_at_utc: row.5,
            });
        }
        Ok(records)
    }

    /// Lists all monoliths recorded for `season_id` ordered by stratum depth and insertion id.
    pub fn list_monoliths(&self, season_id: u64) -> Result<Vec<MonolithRecord>, VaultError> {
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let mut stmt = self.conn.prepare(
            "SELECT id, season_id, origin_civ_number, settlement_id, stratum_tier,
                    title, inscription_payload, coords_lat_deg, coords_lon_deg,
                    weathering_integrity, discovered_in_current_epoch, is_cross_season_relic,
                    created_at_utc
             FROM deep_crust_monoliths
             WHERE season_id = ?1
             ORDER BY stratum_tier ASC, id ASC",
        )?;

        let rows = stmt.query_map(params![season_i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, f64>(7)?,
                r.get::<_, f64>(8)?,
                r.get::<_, f64>(9)?,
                r.get::<_, i64>(10)?,
                r.get::<_, i64>(11)?,
                r.get::<_, String>(12)?,
            ))
        })?;

        let mut records = Vec::new();
        for row in rows {
            let row = row?;
            records.push(MonolithRecord {
                id: row.0,
                season_id: i64_to_u64(row.1, "season_id")?,
                origin_civ_number: i64_to_u64(row.2, "origin_civ_number")?,
                settlement_id: row.3,
                stratum_tier: u8::try_from(row.4).map_err(|_| {
                    VaultError::InvalidState(format!("invalid stratum_tier in db: {}", row.4))
                })?,
                title: row.5,
                inscription_payload: row.6,
                coords_lat_deg: row.7 as f32,
                coords_lon_deg: row.8 as f32,
                weathering_integrity: (row.9 as f32).clamp(0.0, 1.0),
                discovered_in_current_epoch: row.10 != 0,
                is_cross_season_relic: row.11 != 0,
                created_at_utc: row.12,
            });
        }
        Ok(records)
    }

    /// Appends a historical event notice to the season chronicle index.
    pub fn append_chronicle(
        &self,
        season_id: u64,
        notice: &EpochEventNotice,
    ) -> Result<(), VaultError> {
        let now = now_utc_rfc3339();
        self.conn.execute(
            "INSERT INTO chronicle_events (
                season_id, epoch_id, civ_number, event_code, headline, detail,
                sim_time_years, recorded_at_utc
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                u64_to_i64(season_id, "season_id")?,
                u64_to_i64(notice.epoch_id, "epoch_id")?,
                u64_to_i64(notice.civ_number, "civ_number")?,
                notice.event_code,
                notice.headline,
                notice.detail,
                notice.sim_time_years,
                now,
            ],
        )?;
        Ok(())
    }

    /// Lists up to `limit` most recent chronicle events for `season_id` in chronological order.
    pub fn list_chronicles(
        &self,
        season_id: u64,
        limit: usize,
    ) -> Result<Vec<ChronicleRecord>, VaultError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let sql_limit = i64::try_from(limit).unwrap_or(i64::MAX);

        let mut stmt = self.conn.prepare(
            "SELECT id, season_id, epoch_id, civ_number, event_code, headline,
                    detail, sim_time_years, recorded_at_utc
             FROM (
                 SELECT id, season_id, epoch_id, civ_number, event_code, headline,
                        detail, sim_time_years, recorded_at_utc
                 FROM chronicle_events
                 WHERE season_id = ?1
                 ORDER BY id DESC
                 LIMIT ?2
             )
             ORDER BY id ASC",
        )?;

        let rows = stmt.query_map(params![season_i64, sql_limit], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, f64>(7)?,
                r.get::<_, String>(8)?,
            ))
        })?;

        let mut records = Vec::new();
        for row in rows {
            let row = row?;
            records.push(ChronicleRecord {
                id: row.0,
                season_id: i64_to_u64(row.1, "season_id")?,
                epoch_id: i64_to_u64(row.2, "epoch_id")?,
                civ_number: i64_to_u64(row.3, "civ_number")?,
                event_code: row.4,
                headline: row.5,
                detail: row.6,
                sim_time_years: row.7,
                recorded_at_utc: row.8,
            });
        }
        Ok(records)
    }

    /// Lists archived season summaries ordered chronologically by `season_id`.
    pub fn list_archived_seasons(&self) -> Result<Vec<ArchivedSeasonSummary>, VaultError> {
        let mut stmt = self.conn.prepare(
            "SELECT season_id, max_civ_number, highest_level, archive_file, archived_at_utc
             FROM archived_seasons
             ORDER BY season_id ASC",
        )?;

        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;

        let mut summaries = Vec::new();
        for row in rows {
            let row = row?;
            summaries.push(ArchivedSeasonSummary {
                season_id: i64_to_u64(row.0, "season_id")?,
                max_civ_number: i64_to_u64(row.1, "max_civ_number")?,
                highest_level: row.2,
                archive_file: row.3,
                archived_at_utc: row.4,
            });
        }
        Ok(summaries)
    }

    /// Automatically dehydrates an offline player into their settlement's deep subterranean vault.
    pub fn store_offline_player_roll(
        &self,
        season_id: u64,
        player_handle: &str,
        settlement_id: &str,
        dehydrated_at_civ: u64,
        sim_time_years: f64,
    ) -> Result<(), VaultError> {
        let now = now_utc_rfc3339();
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let civ_i64 = u64_to_i64(dehydrated_at_civ, "dehydrated_at_civ")?;
        let (max_temp, max_roche) = vault_thresholds_for_tier(DEFAULT_VAULT_DEPTH_TIER);

        let tx = self.conn.unchecked_transaction()?;

        tx.execute(
            "INSERT INTO subterranean_vaults (
                season_id, settlement_id, vault_depth_tier, structural_integrity,
                max_temp_kelvin, max_roche_ratio, survived, created_at_utc, updated_at_utc
            ) VALUES (?1, ?2, ?3, 1.0, ?4, ?5, 1, ?6, ?6)
            ON CONFLICT(season_id, settlement_id) DO UPDATE SET
                vault_depth_tier = excluded.vault_depth_tier,
                structural_integrity = 1.0,
                max_temp_kelvin = excluded.max_temp_kelvin,
                max_roche_ratio = excluded.max_roche_ratio,
                survived = 1,
                updated_at_utc = excluded.updated_at_utc
            WHERE subterranean_vaults.survived = 0",
            params![
                season_i64,
                settlement_id,
                i64::from(DEFAULT_VAULT_DEPTH_TIER),
                max_temp as f64,
                max_roche as f64,
                now,
            ],
        )?;

        let vault_id: i64 = tx.query_row(
            "SELECT id FROM subterranean_vaults WHERE season_id = ?1 AND settlement_id = ?2",
            params![season_i64, settlement_id],
            |r| r.get(0),
        )?;

        tx.execute(
            "INSERT INTO offline_player_rolls (
                player_handle, season_id, settlement_id, vault_id,
                dehydrated_at_civ, dehydrated_sim_years, vault_depth_tier, survived, stored_at_utc
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8)
            ON CONFLICT(season_id, player_handle) DO UPDATE SET
                settlement_id = excluded.settlement_id,
                vault_id = excluded.vault_id,
                dehydrated_at_civ = excluded.dehydrated_at_civ,
                dehydrated_sim_years = excluded.dehydrated_sim_years,
                vault_depth_tier = excluded.vault_depth_tier,
                survived = 1,
                stored_at_utc = excluded.stored_at_utc",
            params![
                player_handle,
                season_i64,
                settlement_id,
                vault_id,
                civ_i64,
                sim_time_years.max(0.0),
                i64::from(DEFAULT_VAULT_DEPTH_TIER),
                now,
            ],
        )?;

        tx.commit()?;
        Ok(())
    }

    /// Rehydrates a returning player from their offline dry vault roll and produces a canonical
    /// cross-civilization wakeup chronicle summarizing the intervening history.
    ///
    /// Returns `Ok(None)` if no stored roll exists for `(season_id, player_handle)`.
    pub fn rehydrate_returning_player(
        &self,
        season_id: u64,
        player_handle: &str,
        current_civ: u64,
        current_sim_time_years: f64,
    ) -> Result<Option<String>, VaultError> {
        let season_i64 = u64_to_i64(season_id, "season_id")?;

        let tx = self.conn.unchecked_transaction()?;

        let roll_opt = tx
            .query_row(
                "SELECT id, settlement_id, dehydrated_at_civ, dehydrated_sim_years, survived
                 FROM offline_player_rolls
                 WHERE season_id = ?1 AND player_handle = ?2",
                params![season_i64, player_handle],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, f64>(3)?,
                        r.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;

        let Some((roll_id, settlement_id, dehydrated_civ_i64, dehydrated_years, survived_flag)) =
            roll_opt
        else {
            tx.commit()?;
            return Ok(None);
        };

        let dehydrated_civ = i64_to_u64(dehydrated_civ_i64, "dehydrated_at_civ")?;
        let elapsed_years = (current_sim_time_years - dehydrated_years).max(0.0);
        let elapsed_hours = (elapsed_years * TRISOLARAN_HOURS_PER_YEAR).round() as u64;
        let hours_str = format_thousands(elapsed_hours);
        let current_label = format_civ_label(current_civ);

        let mut stmt = tx.prepare(
            "SELECT civ_number, headline
             FROM chronicle_events
             WHERE season_id = ?1 AND civ_number >= ?2 AND civ_number <= ?3
             ORDER BY civ_number ASC, id ASC
             LIMIT ?4",
        )?;

        let events: Vec<(u64, String)> = stmt
            .query_map(
                params![
                    season_i64,
                    dehydrated_civ_i64,
                    u64_to_i64(current_civ, "current_civ")?,
                    MAX_WAKEUP_CHRONICLE_EVENTS as i64,
                ],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
            )?
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter_map(|(civ, headline)| {
                i64_to_u64(civ, "civ_number").ok().map(|c| (c, headline))
            })
            .collect();
        drop(stmt);

        let intervening_summary = if !events.is_empty() {
            let entries: Vec<String> = events
                .iter()
                .map(|(civ, headline)| format!("第 {civ:03} 号文明：{headline}"))
                .collect();
            format!("期间{}。", entries.join("；"))
        } else if current_civ > dehydrated_civ {
            let prev = current_civ.saturating_sub(1);
            if prev > dehydrated_civ {
                format!("期间第 {dehydrated_civ:03} 至 {prev:03} 号文明相继更迭。")
            } else {
                format!("期间第 {dehydrated_civ:03} 号文明已告覆灭。")
            }
        } else {
            "期间地表尚在同一纪元演进之中。".to_string()
        };

        let chronicle = if survived_flag != 0 {
            format!(
                "你在{settlement_id}深层石仓中沉睡了 {hours_str} 个三体时（约 {elapsed_years:.2} 三体年）。{intervening_summary}刚刚，{current_label}的拓荒者启封了那座古老干仓，将你的皮卷抛入春水浸泡——你已苏醒，欢迎来到 {current_label}。"
            )
        } else {
            format!(
                "你在{settlement_id}的原初石仓已于末日灾变中损毁（沉睡约 {hours_str} 个三体时）。{intervening_summary}依托物种融合记忆基线，{current_label}的聚落为你重构了先验意识——欢迎来到 {current_label}。"
            )
        };

        tx.execute(
            "DELETE FROM offline_player_rolls WHERE id = ?1",
            params![roll_id],
        )?;
        tx.commit()?;

        Ok(Some(chronicle))
    }

    /// Executes an in-universe `Epoch Wipe` (`Civ #N -> Civ #(N+1)`).
    ///
    /// Preserves `season_id`, 512-bit `phase_space_blob_json` orbital continuity,
    /// synchronous-orbit shipyard state (`exodus_ships_completed`, `exodus_fleet_ignited`),
    /// and `pioneer_hall_of_fame`; weathers shallow monoliths while shielding deep bedrock
    /// strata; filters subterranean survival vaults and offline player rolls against
    /// catastrophe thresholds; and monotonically advances `species_memory_baseline`.
    ///
    /// Returns the newly updated `species_memory_baseline`.
    pub fn record_epoch_wipe(
        &self,
        new_epoch_id: u64,
        next_civ_counter: u64,
        peak_temp_kelvin: f32,
        peak_roche_ratio: f32,
        survival_years: f64,
        phase_space_blob_json: &str,
    ) -> Result<f32, VaultError> {
        let now = now_utc_rfc3339();
        let tx = self.conn.unchecked_transaction()?;

        let (season_i64, current_baseline_f64): (i64, f64) = tx.query_row(
            "SELECT season_id, species_memory_baseline FROM universe_checkpoint WHERE id = 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;

        let current_baseline = (current_baseline_f64 as f32).clamp(0.0, 1.0);
        let new_baseline =
            advance_species_memory_baseline(current_baseline, peak_temp_kelvin, survival_years);

        // Layer 1: Apply thermal/tidal weathering and re-bury deep monoliths for re-excavation.
        let monolith_rows: Vec<(i64, i64, f64, i64)> = {
            let mut stmt = tx.prepare(
                "SELECT id, stratum_tier, weathering_integrity, is_cross_season_relic
                 FROM deep_crust_monoliths
                 WHERE season_id = ?1",
            )?;
            let mapped = stmt.query_map(params![season_i64], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })?;
            mapped.collect::<Result<Vec<_>, _>>()?
        };

        for (id, tier_i64, integrity_f64, is_relic_i64) in monolith_rows {
            let tier = u8::try_from(tier_i64).unwrap_or(1).clamp(1, 9);
            let is_relic = is_relic_i64 != 0;
            let next_integrity = weathered_integrity(
                integrity_f64 as f32,
                tier,
                is_relic,
                peak_temp_kelvin,
                peak_roche_ratio,
            );
            // Shallow starter heritage (tier 1..=2) remains accessible on the surface if intact;
            // deep strata (tier >= 3) and cross-season relics require re-excavation next epoch.
            let discovered_flag: i64 = if tier <= 2 && !is_relic && next_integrity > 0.05 {
                1
            } else {
                0
            };
            tx.execute(
                "UPDATE deep_crust_monoliths
                 SET weathering_integrity = ?1,
                     discovered_in_current_epoch = ?2
                 WHERE id = ?3",
                params![next_integrity as f64, discovered_flag, id],
            )?;
        }

        // Layer 2: Filter subterranean dry vaults and linked offline rolls against catastrophe peaks.
        let vault_rows: Vec<(i64, f64, f64, f64, i64)> = {
            let mut stmt = tx.prepare(
                "SELECT id, structural_integrity, max_temp_kelvin, max_roche_ratio, survived
                 FROM subterranean_vaults
                 WHERE season_id = ?1",
            )?;
            let mapped = stmt.query_map(params![season_i64], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, f64>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, f64>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })?;
            mapped.collect::<Result<Vec<_>, _>>()?
        };

        for (vault_id, integrity_f64, max_temp_f64, max_roche_f64, prev_survived) in vault_rows {
            if prev_survived == 0 {
                continue;
            }
            let thermal_ratio = if max_temp_f64 > 0.0 {
                (peak_temp_kelvin as f64) / max_temp_f64
            } else {
                2.0
            };
            let tidal_ratio = if max_roche_f64 > 0.0 {
                (peak_roche_ratio as f64) / max_roche_f64
            } else {
                2.0
            };
            let peak_ratio = thermal_ratio.max(tidal_ratio);

            let (next_integrity, next_survived) = if peak_ratio <= 1.0 {
                let wear = 0.02 * peak_ratio.max(0.0);
                ((integrity_f64 - wear).max(0.1), 1_i64)
            } else if peak_ratio >= 1.15 {
                (0.0, 0_i64)
            } else {
                let breach = 0.50 + 0.50 * (peak_ratio - 1.0);
                let rem = (integrity_f64 - breach).max(0.0);
                (rem, i64::from(rem > 0.05))
            };

            tx.execute(
                "UPDATE subterranean_vaults
                 SET structural_integrity = ?1,
                     survived = ?2,
                     updated_at_utc = ?3
                 WHERE id = ?4",
                params![next_integrity, next_survived, now, vault_id],
            )?;

            if next_survived == 0 {
                tx.execute(
                    "UPDATE offline_player_rolls
                     SET survived = 0
                     WHERE vault_id = ?1",
                    params![vault_id],
                )?;
            }
        }

        // Layer 3 & Checkpoint: Preserve season_id and 512-bit phase-space continuity.
        tx.execute(
            "UPDATE universe_checkpoint
             SET epoch_id = ?1,
                 global_civ_counter = ?2,
                 species_memory_baseline = ?3,
                 phase_space_blob_json = ?4,
                 updated_at_utc = ?5
             WHERE id = 1",
            params![
                u64_to_i64(new_epoch_id, "new_epoch_id")?,
                u64_to_i64(next_civ_counter, "next_civ_counter")?,
                new_baseline as f64,
                phase_space_blob_json,
                now,
            ],
        )?;

        tx.commit()?;
        Ok(new_baseline)
    }

    /// Executes an administrative `UNIVERSE RESET` (`civ192-server admin reset --hard`).
    ///
    /// Archives the outgoing season's public chronicle and monolith index to
    /// `<archive_dir>/chronicle-season-<season_id>.json` (strictly omitting 512-bit
    /// phase-space vectors), resets the active universe back to Tabula Rasa `Civ #000`,
    /// increments `season_id`, and optionally buries a deep `stratum_tier = 9`
    /// cross-season relic monolith when `opts.keep_relic` is enabled.
    pub fn execute_admin_reset(
        &self,
        opts: &ResetOptions,
        new_phase_space_blob_json: Option<&str>,
    ) -> Result<ResetReport, VaultError> {
        if !opts.hard {
            return Err(VaultError::HardFlagRequired);
        }

        let (seed_mode, seed_sha256) = resolve_seed_mode(opts.seed_hex.as_deref())?;
        let cp = self.load_checkpoint()?;
        let prev_season = cp.season_id;
        let new_season = prev_season.checked_add(1).ok_or_else(|| {
            VaultError::InvalidState("season_id overflow during universe reset".to_string())
        })?;
        let now = now_utc_rfc3339();

        let monoliths = self.list_monoliths(prev_season)?;
        let chronicles = self.list_all_chronicles_asc(prev_season)?;
        let pioneers = self.list_pioneers(prev_season)?;

        let max_civ_number = chronicles
            .iter()
            .map(|c| c.civ_number)
            .chain(monoliths.iter().map(|m| m.origin_civ_number))
            .chain(pioneers.iter().map(|p| p.origin_civ_number))
            .chain(std::iter::once(cp.global_civ_counter))
            .max()
            .unwrap_or(0);
        let highest_level = progression_level_to_str(cp.progression_level).to_string();

        // Build and persist public museum archive (no phase_space vectors leaked).
        fs::create_dir_all(&opts.archive_dir)?;
        let archive_filename = format!("chronicle-season-{prev_season}.json");
        let archive_path = opts.archive_dir.join(&archive_filename);

        let archive_doc = SeasonArchiveDocument {
            season_id: prev_season,
            max_civ_number,
            highest_level: highest_level.clone(),
            final_epoch_id: cp.epoch_id,
            final_species_memory_baseline: cp.species_memory_baseline,
            giant_moon_formed: cp.giant_moon_present,
            exodus_ships_completed: cp.exodus_ships_completed,
            exodus_fleet_ignited: cp.exodus_fleet_ignited,
            archived_at_utc: now.clone(),
            chronicle_events: chronicles,
            monoliths,
            pioneers,
        };

        let archive_bytes = serde_json::to_vec_pretty(&archive_doc)?;
        let mut archive_hasher = Sha256::new();
        archive_hasher.update(&archive_bytes);
        let archive_sha256 = hex::encode(archive_hasher.finalize());

        write_file_atomic(&archive_path, &archive_bytes)?;
        let archive_path_str = archive_path.to_string_lossy().into_owned();

        let final_phase_space_blob = match new_phase_space_blob_json {
            Some(blob) => blob.to_string(),
            None => serde_json::json!({
                "source": seed_mode,
                "seed_sha256": seed_sha256,
                "precision_bits": 512,
                "initialized_at_utc": now,
            })
            .to_string(),
        };

        let prev_season_i64 = u64_to_i64(prev_season, "prev_season")?;
        let new_season_i64 = u64_to_i64(new_season, "new_season")?;
        let tx = self.conn.unchecked_transaction()?;

        tx.execute(
            "INSERT OR REPLACE INTO archived_seasons (
                season_id, max_civ_number, highest_level, archive_file, archived_at_utc
            ) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                prev_season_i64,
                u64_to_i64(max_civ_number, "max_civ_number")?,
                highest_level,
                archive_path_str,
                now,
            ],
        )?;

        tx.execute(
            "DELETE FROM offline_player_rolls WHERE season_id <= ?1",
            params![prev_season_i64],
        )?;
        tx.execute(
            "DELETE FROM subterranean_vaults WHERE season_id <= ?1",
            params![prev_season_i64],
        )?;
        tx.execute(
            "DELETE FROM deep_crust_monoliths WHERE season_id <= ?1",
            params![prev_season_i64],
        )?;
        tx.execute(
            "DELETE FROM chronicle_events WHERE season_id <= ?1",
            params![prev_season_i64],
        )?;
        tx.execute(
            "DELETE FROM pioneer_hall_of_fame WHERE season_id <= ?1",
            params![prev_season_i64],
        )?;

        tx.execute(
            "UPDATE universe_checkpoint
             SET season_id = ?1,
                 epoch_id = 0,
                 global_civ_counter = 0,
                 progression_level = ?2,
                 giant_moon_present = 0,
                 species_memory_baseline = 0.0,
                 phase_space_blob_json = ?3,
                 exodus_ships_completed = 0,
                 exodus_fleet_ignited = 0,
                 updated_at_utc = ?4
             WHERE id = 1",
            params![
                new_season_i64,
                progression_level_to_str(GameProgressionLevel::Level1CosmicStructure),
                final_phase_space_blob,
                now,
            ],
        )?;

        if opts.keep_relic {
            let relic_title = format!("第 {prev_season} 赛季终局遗物石碑");
            let relic_payload = serde_json::json!({
                "relic_type": "CROSS_SEASON_SUMMARY",
                "origin_season_id": prev_season,
                "max_civ_number": max_civ_number,
                "highest_level": archive_doc.highest_level,
                "monolith_count": archive_doc.monoliths.len(),
                "chronicle_event_count": archive_doc.chronicle_events.len(),
                "archive_file": archive_filename,
                "archive_sha256": archive_sha256,
            })
            .to_string();

            tx.execute(
                "INSERT INTO deep_crust_monoliths (
                    season_id, origin_civ_number, settlement_id, stratum_tier,
                    title, inscription_payload, coords_lat_deg, coords_lon_deg,
                    weathering_integrity, discovered_in_current_epoch, is_cross_season_relic,
                    created_at_utc
                ) VALUES (?1, 0, ?2, 9, ?3, ?4, 0.0, 0.0, 1.0, 0, 1, ?5)",
                params![
                    new_season_i64,
                    RELIC_SETTLEMENT_ID,
                    relic_title,
                    relic_payload,
                    now,
                ],
            )?;
        }

        tx.commit()?;

        Ok(ResetReport {
            previous_season_id: prev_season,
            new_season_id: new_season,
            archived_chronicle_path: archive_path_str,
            relic_preserved: opts.keep_relic,
            new_civ_label: format_civ_label(0),
            seed_mode,
        })
    }

    fn list_all_chronicles_asc(&self, season_id: u64) -> Result<Vec<ChronicleRecord>, VaultError> {
        let season_i64 = u64_to_i64(season_id, "season_id")?;
        let mut stmt = self.conn.prepare(
            "SELECT id, season_id, epoch_id, civ_number, event_code, headline,
                    detail, sim_time_years, recorded_at_utc
             FROM chronicle_events
             WHERE season_id = ?1
             ORDER BY id ASC",
        )?;

        let rows = stmt.query_map(params![season_i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, f64>(7)?,
                r.get::<_, String>(8)?,
            ))
        })?;

        let mut records = Vec::new();
        for row in rows {
            let row = row?;
            records.push(ChronicleRecord {
                id: row.0,
                season_id: i64_to_u64(row.1, "season_id")?,
                epoch_id: i64_to_u64(row.2, "epoch_id")?,
                civ_number: i64_to_u64(row.3, "civ_number")?,
                event_code: row.4,
                headline: row.5,
                detail: row.6,
                sim_time_years: row.7,
                recorded_at_utc: row.8,
            });
        }
        Ok(records)
    }
}

fn resolve_seed_mode(seed_hex: Option<&str>) -> Result<(String, String), VaultError> {
    if let Some(raw) = seed_hex {
        let cleaned = raw
            .trim()
            .strip_prefix("0x")
            .or_else(|| raw.trim().strip_prefix("0X"))
            .unwrap_or_else(|| raw.trim());
        if cleaned.is_empty() || !cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(VaultError::InvalidSeedHex(raw.to_string()));
        }
        let mut hasher = Sha256::new();
        hasher.update(cleaned.to_ascii_lowercase().as_bytes());
        let digest = hex::encode(hasher.finalize());
        Ok((format!("DETERMINISTIC_SEED:{}", &digest[..12]), digest))
    } else {
        let mut entropy = [0u8; 64]; // 512-bit hardware/OS entropy
        OsRng.fill_bytes(&mut entropy);
        let mut hasher = Sha256::new();
        hasher.update(entropy);
        let digest = hex::encode(hasher.finalize());
        Ok(("QUANTUM_OS_ENTROPY_512BIT".to_string(), digest))
    }
}

fn write_file_atomic(target: &Path, bytes: &[u8]) -> Result<(), VaultError> {
    let tmp_name = format!(
        ".{}.tmp",
        target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("archive")
    );
    let tmp_path = target.with_file_name(tmp_name);
    fs::write(&tmp_path, bytes)?;
    fs::rename(&tmp_path, target)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("civ192_vault_{label}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn fresh_genesis_starts_tabula_rasa_civ_000() {
        let vault = HeritageVault::open_in_memory().expect("open in-memory vault");
        let cp = vault.load_checkpoint().expect("load checkpoint");

        assert_eq!(cp.season_id, 1);
        assert_eq!(cp.epoch_id, 0);
        assert_eq!(cp.global_civ_counter, 0);
        assert_eq!(format_civ_label(cp.global_civ_counter), "Civ #000");
        assert_eq!(
            cp.progression_level,
            GameProgressionLevel::Level1CosmicStructure
        );
        assert!(!cp.giant_moon_present);
        assert_eq!(cp.species_memory_baseline, 0.0);
        assert!(cp.phase_space_blob_json.is_none());
        assert_eq!(cp.exodus_ships_completed, 0);
        assert!(!cp.exodus_fleet_ignited);

        assert!(vault.list_monoliths(1).expect("list monoliths").is_empty());
        assert_eq!(vault.count_monoliths_by_discovery(1).expect("count"), (0, 0));
        assert!(vault.list_pioneers(1).expect("list pioneers").is_empty());
        assert!(vault
            .list_chronicles(1, 50)
            .expect("list chronicles")
            .is_empty());
        assert!(vault
            .list_archived_seasons()
            .expect("list archives")
            .is_empty());
    }

    #[test]
    fn epoch_wipe_preserves_phase_space_weathers_strata_and_rehydrates_offline_roll() {
        let vault = HeritageVault::open_in_memory().expect("open vault");
        let orbital_blob = r#"{"precision_bits":512,"state_vec":["0x9f4a...","0xc108..."]}"#;

        let shallow = vault
            .engrave_monolith(
                1,
                0,
                "east-basin",
                1,
                "Surface Sundial Notes",
                "two flying stars observed",
                34.2,
                108.9,
            )
            .expect("engrave shallow");
        let deep = vault
            .engrave_monolith(
                1,
                0,
                "east-basin",
                5,
                "Granite Polarization Tablet",
                "d <= Rc corona law",
                34.2,
                109.1,
            )
            .expect("engrave deep");

        vault
            .store_offline_player_roll(1, "wang-miao", "朝歌三号", 137, 100.0)
            .expect("store offline roll");

        // Record epoch wipe at severe heat/tidal levels below tier-3 vault breach threshold.
        let b1 = vault
            .record_epoch_wipe(1, 138, 1_900.0, 0.95, 12.5, orbital_blob)
            .expect("first wipe");
        assert!(b1 > 0.0 && b1 < 1.0);

        let cp = vault.load_checkpoint().expect("load checkpoint after wipe");
        assert_eq!(cp.season_id, 1);
        assert_eq!(cp.epoch_id, 1);
        assert_eq!(cp.global_civ_counter, 138);
        assert_eq!(cp.species_memory_baseline, b1);
        assert_eq!(cp.phase_space_blob_json.as_deref(), Some(orbital_blob));

        // Verify shallow monolith weathered significantly while deep granite endured.
        let monoliths = vault.list_monoliths(1).expect("list monoliths");
        let m_shallow = monoliths.iter().find(|m| m.id == shallow.id).unwrap();
        let m_deep = monoliths.iter().find(|m| m.id == deep.id).unwrap();
        assert!(m_shallow.weathering_integrity < 0.40);
        assert!(m_shallow.discovered_in_current_epoch);
        assert!(m_deep.weathering_integrity > 0.96);
        assert!(!m_deep.discovered_in_current_epoch);

        // Excavating the deep monolith transitions discovered flag cleanly once.
        assert!(vault.excavate_monolith(deep.id).expect("excavate deep"));
        assert!(!vault
            .excavate_monolith(deep.id)
            .expect("re-excavate returns false"));

        // Instant zero-duration wipe still monotonically advances species_memory_baseline.
        let b2 = vault
            .record_epoch_wipe(2, 139, 1_200.0, 0.4, 0.0, orbital_blob)
            .expect("second wipe");
        assert!(b2 > b1 && b2 < 1.0);

        vault
            .append_chronicle(
                1,
                &EpochEventNotice {
                    epoch_id: 1,
                    civ_number: 137,
                    event_code: "ETERNAL_NIGHT".to_string(),
                    headline: "毁于四十八年长夜".to_string(),
                    detail: "三颗飞星同时出现".to_string(),
                    sim_time_years: 112.5,
                },
            )
            .expect("append 137");
        vault
            .append_chronicle(
                1,
                &EpochEventNotice {
                    epoch_id: 2,
                    civ_number: 138,
                    event_code: "DUAL_SUN_ZENITH".to_string(),
                    headline: "毁于双日凌空".to_string(),
                    detail: "地表海盆汽化".to_string(),
                    sim_time_years: 143.8,
                },
            )
            .expect("append 138");

        let wakeup = vault
            .rehydrate_returning_player(1, "wang-miao", 140, 143.86)
            .expect("rehydrate")
            .expect("wakeup message present");
        assert!(wakeup.contains("朝歌三号"));
        assert!(wakeup.contains("第 137 号文明：毁于四十八年长夜"));
        assert!(wakeup.contains("第 138 号文明：毁于双日凌空"));
        assert!(wakeup.contains("Civ #140"));
        assert!(wakeup.contains("384,214"));

        // Second rehydration returns None after roll consumption.
        assert!(vault
            .rehydrate_returning_player(1, "wang-miao", 140, 144.0)
            .expect("rehydrate again")
            .is_none());
    }

    #[test]
    fn vault_breach_marks_offline_roll_destroyed_on_extreme_catastrophe() {
        let vault = HeritageVault::open_in_memory().expect("open vault");
        vault
            .store_offline_player_roll(1, "lin-shan", "east-basin", 10, 5.0)
            .expect("store roll");
        vault
            .record_epoch_wipe(1, 11, 4_500.0, 1.8, 2.0, r#"{"state":"extreme"}"#)
            .expect("extreme wipe");

        let msg = vault
            .rehydrate_returning_player(1, "lin-shan", 11, 15.0)
            .expect("rehydrate")
            .expect("message present");
        assert!(msg.contains("原初石仓已于末日灾变中损毁"));
        assert!(msg.contains("物种融合记忆基线"));
        assert!(msg.contains("Civ #011"));

        // Rebuilt settlement vault in next civilization accepts new offline rolls safely.
        vault
            .store_offline_player_roll(1, "lin-shan-2", "east-basin", 11, 16.0)
            .expect("store roll in rebuilt vault");
        vault
            .record_epoch_wipe(2, 12, 900.0, 0.5, 4.0, r#"{"state":"mild"}"#)
            .expect("mild wipe");
        let msg2 = vault
            .rehydrate_returning_player(1, "lin-shan-2", 12, 20.0)
            .expect("rehydrate rebuilt")
            .expect("message present");
        assert!(msg2.contains("深层石仓中沉睡了"));
        assert!(msg2.contains("Civ #012"));
    }

    #[test]
    fn persistent_db_enables_wal_mode_and_foreign_keys() {
        let tmp_dir = make_temp_dir("pragmas");
        let db_path = tmp_dir.join("universe.db");
        let vault = HeritageVault::open(&db_path).expect("open db");

        let journal_mode: String = vault
            .conn
            .query_row("PRAGMA journal_mode;", [], |r| r.get(0))
            .expect("query journal_mode");
        let foreign_keys: i64 = vault
            .conn
            .query_row("PRAGMA foreign_keys;", [], |r| r.get(0))
            .expect("query foreign_keys");
        assert_eq!(journal_mode.to_ascii_lowercase(), "wal");
        assert_eq!(foreign_keys, 1);

        drop(vault);
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn admin_reset_requires_hard_archives_season_resets_civ_000_and_keeps_relic() {
        let tmp_dir = make_temp_dir("reset");
        let db_path = tmp_dir.join("universe.db");
        let archive_dir = tmp_dir.join("archives");

        let vault = HeritageVault::open(&db_path).expect("open persistent db");
        let mut cp = vault.load_checkpoint().expect("load checkpoint");
        cp.epoch_id = 12;
        cp.global_civ_counter = 192;
        cp.progression_level = GameProgressionLevel::Pivot192ChaosUnsolvable;
        cp.giant_moon_present = true;
        cp.species_memory_baseline = 0.62;
        cp.phase_space_blob_json = Some(r#"{"pos_x":"SECRET_512BIT"}"#.to_string());
        vault.save_checkpoint(&cp).expect("save checkpoint");

        vault
            .engrave_monolith(
                1,
                192,
                "qin-plateau",
                4,
                "Giant Pendulum Proof",
                "three-body motion exhibits positive Lyapunov exponent",
                31.2,
                121.5,
            )
            .expect("engrave monolith");

        vault
            .append_chronicle(
                1,
                &EpochEventNotice {
                    epoch_id: 12,
                    civ_number: 192,
                    event_code: "PIVOT_192".to_string(),
                    headline: "第 192 号文明证出混沌不可解".to_string(),
                    detail: "竖立巨型金属单摆".to_string(),
                    sim_time_years: 842.0,
                },
            )
            .expect("append chronicle");

        // Refuses reset without --hard flag.
        let soft_err = vault
            .execute_admin_reset(
                &ResetOptions {
                    hard: false,
                    seed_hex: None,
                    keep_relic: true,
                    archive_dir: archive_dir.clone(),
                },
                None,
            )
            .expect_err("must require hard flag");
        assert!(matches!(soft_err, VaultError::HardFlagRequired));

        let report = vault
            .execute_admin_reset(
                &ResetOptions {
                    hard: true,
                    seed_hex: Some("9F4A0011C108".to_string()),
                    keep_relic: true,
                    archive_dir: archive_dir.clone(),
                },
                Some(r#"{"seed":"new_512bit_state"}"#),
            )
            .expect("hard reset");

        assert_eq!(report.previous_season_id, 1);
        assert_eq!(report.new_season_id, 2);
        assert!(report.relic_preserved);
        assert_eq!(report.new_civ_label, "Civ #000");
        assert!(report.seed_mode.starts_with("DETERMINISTIC_SEED:"));

        // Verify archived JSON file exists and omits server-private phase-space data.
        let archive_path = archive_dir.join("chronicle-season-1.json");
        assert!(archive_path.exists());
        let archive_text = fs::read_to_string(&archive_path).expect("read archive");
        assert!(!archive_text.contains("SECRET_512BIT"));
        assert!(!archive_text.contains("phase_space"));
        assert!(archive_text.contains("Giant Pendulum Proof"));
        assert!(archive_text.contains("PIVOT_192"));

        let archived_rows = vault.list_archived_seasons().expect("list archived");
        assert_eq!(archived_rows.len(), 1);
        assert_eq!(archived_rows[0].season_id, 1);
        assert_eq!(archived_rows[0].max_civ_number, 192);
        assert_eq!(archived_rows[0].highest_level, "PIVOT192_CHAOS_UNSOLVABLE");

        // Verify reset strictly back to Tabula Rasa Civ #000 in Season 2.
        let new_cp = vault.load_checkpoint().expect("load new checkpoint");
        assert_eq!(new_cp.season_id, 2);
        assert_eq!(new_cp.epoch_id, 0);
        assert_eq!(new_cp.global_civ_counter, 0);
        assert_eq!(
            new_cp.progression_level,
            GameProgressionLevel::Level1CosmicStructure
        );
        assert!(!new_cp.giant_moon_present);
        assert_eq!(new_cp.species_memory_baseline, 0.0);
        assert_eq!(new_cp.exodus_ships_completed, 0);
        assert!(!new_cp.exodus_fleet_ignited);
        assert_eq!(
            new_cp.phase_space_blob_json.as_deref(),
            Some(r#"{"seed":"new_512bit_state"}"#)
        );

        // Verify old season data cleared and single hidden deep-stratum cross-season relic buried.
        assert!(vault.list_monoliths(1).expect("old monoliths").is_empty());
        assert!(vault
            .list_chronicles(1, 50)
            .expect("old chronicles")
            .is_empty());

        let s2_monoliths = vault.list_monoliths(2).expect("s2 monoliths");
        assert_eq!(s2_monoliths.len(), 1);
        let relic = &s2_monoliths[0];
        assert_eq!(relic.stratum_tier, 9);
        assert!(relic.is_cross_season_relic);
        assert!(!relic.discovered_in_current_epoch);
        assert_eq!(relic.weathering_integrity, 1.0);
        assert!(relic.inscription_payload.contains("PIVOT192_CHAOS_UNSOLVABLE"));

        drop(vault);
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn admin_reset_without_keep_relic_leaves_season_2_completely_empty() {
        let tmp_dir = make_temp_dir("reset_clean");
        let vault = HeritageVault::open_in_memory().expect("open vault");
        let report = vault
            .execute_admin_reset(
                &ResetOptions {
                    hard: true,
                    seed_hex: None,
                    keep_relic: false,
                    archive_dir: tmp_dir.clone(),
                },
                None,
            )
            .expect("reset");

        assert!(!report.relic_preserved);
        assert_eq!(report.seed_mode, "QUANTUM_OS_ENTROPY_512BIT");
        assert!(vault.list_monoliths(2).expect("list s2").is_empty());
        assert!(tmp_dir.join("chronicle-season-1.json").exists());

        let cp = vault.load_checkpoint().expect("load cp");
        assert_eq!(cp.season_id, 2);
        assert!(cp.phase_space_blob_json.is_some());

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn v010_schema_migrates_non_destructively_and_is_idempotent() {
        let tmp_dir = make_temp_dir("migrate_v010");
        let db_path = tmp_dir.join("universe.db");

        // Simulate a live v0.1.0 universe.db lacking exodus columns and pioneer_hall_of_fame.
        {
            let conn = Connection::open(&db_path).expect("create legacy db");
            conn.execute_batch(
                r#"
                CREATE TABLE universe_checkpoint (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    season_id INTEGER NOT NULL DEFAULT 1,
                    epoch_id INTEGER NOT NULL DEFAULT 0,
                    global_civ_counter INTEGER NOT NULL DEFAULT 0,
                    progression_level TEXT NOT NULL DEFAULT 'LEVEL1_COSMIC_STRUCTURE',
                    giant_moon_present INTEGER NOT NULL DEFAULT 0,
                    species_memory_baseline REAL NOT NULL DEFAULT 0.0,
                    phase_space_blob_json TEXT,
                    updated_at_utc TEXT NOT NULL
                );
                INSERT INTO universe_checkpoint (
                    id, season_id, epoch_id, global_civ_counter, progression_level,
                    giant_moon_present, species_memory_baseline, phase_space_blob_json,
                    updated_at_utc
                ) VALUES (
                    1, 1, 7, 141, 'LEVEL1_COSMIC_STRUCTURE',
                    0, 0.27, '{"legacy":"512bit_ok"}', '2026-01-01T00:00:00Z'
                );
                CREATE TABLE deep_crust_monoliths (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    season_id INTEGER NOT NULL,
                    origin_civ_number INTEGER NOT NULL,
                    settlement_id TEXT NOT NULL,
                    stratum_tier INTEGER NOT NULL CHECK (stratum_tier BETWEEN 1 AND 9),
                    title TEXT NOT NULL,
                    inscription_payload TEXT NOT NULL,
                    coords_lat_deg REAL NOT NULL,
                    coords_lon_deg REAL NOT NULL,
                    weathering_integrity REAL NOT NULL DEFAULT 1.0,
                    discovered_in_current_epoch INTEGER NOT NULL DEFAULT 1,
                    is_cross_season_relic INTEGER NOT NULL DEFAULT 0,
                    created_at_utc TEXT NOT NULL
                );
                INSERT INTO deep_crust_monoliths (
                    season_id, origin_civ_number, settlement_id, stratum_tier,
                    title, inscription_payload, coords_lat_deg, coords_lon_deg,
                    weathering_integrity, discovered_in_current_epoch, is_cross_season_relic,
                    created_at_utc
                ) VALUES (
                    1, 137, 'zhaoge', 3, 'King Wen Trigrams', '48-year night',
                    34.0, 114.0, 0.94, 1, 0, '2026-01-01T00:00:00Z'
                );
                "#,
            )
            .expect("seed legacy schema");
        }

        // First open triggers non-destructive ALTER TABLE + pioneer_hall_of_fame creation.
        {
            let vault = HeritageVault::open(&db_path).expect("open & migrate db");
            let cp = vault.load_checkpoint().expect("load migrated checkpoint");
            assert_eq!(cp.season_id, 1);
            assert_eq!(cp.epoch_id, 7);
            assert_eq!(cp.global_civ_counter, 141);
            assert!((cp.species_memory_baseline - 0.27).abs() < 1e-5);
            assert_eq!(
                cp.phase_space_blob_json.as_deref(),
                Some(r#"{"legacy":"512bit_ok"}"#)
            );
            assert_eq!(cp.exodus_ships_completed, 0);
            assert!(!cp.exodus_fleet_ignited);

            let monoliths = vault.list_monoliths(1).expect("legacy monolith intact");
            assert_eq!(monoliths.len(), 1);
            assert_eq!(monoliths[0].title, "King Wen Trigrams");

            vault
                .record_pioneer_achievement(1, "mozi", "宇宙机械先驱", "MOZI_SPHERE", 141)
                .expect("write pioneer after migration");
            vault
                .save_exodus_progress(128, false)
                .expect("write exodus after migration");
        }

        // Re-open to verify migration idempotency and retained data.
        let vault2 = HeritageVault::open(&db_path).expect("re-open migrated db");
        let cp2 = vault2.load_checkpoint().expect("load cp2");
        assert_eq!(cp2.exodus_ships_completed, 128);
        assert!(!cp2.exodus_fleet_ignited);
        assert_eq!(vault2.list_pioneers(1).expect("pioneers").len(), 1);

        drop(vault2);
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn exodus_progress_and_pioneers_survive_epoch_wipe_and_reset_on_admin_reset() {
        let tmp_dir = make_temp_dir("exodus_pioneers");
        let archive_dir = tmp_dir.join("archives");
        let vault = HeritageVault::open_in_memory().expect("open vault");

        // Clamping safeguard on save_exodus_progress.
        vault
            .save_exodus_progress(1_500, false)
            .expect("save clamped exodus");
        assert_eq!(
            vault.load_checkpoint().expect("load").exodus_ships_completed,
            EXODUS_FLEET_TARGET_SHIPS
        );

        vault
            .save_exodus_progress(420, false)
            .expect("save partial fleet");

        // Blank handle is silently ignored.
        vault
            .record_pioneer_achievement(1, "   ", "无效称号", "NOOP", 180)
            .expect("ignore blank handle");
        assert!(vault.list_pioneers(1).expect("pioneers").is_empty());
        assert!(vault
            .lookup_pioneer_greeting(1, "   ", 183)
            .expect("blank lookup")
            .is_none());

        // Record pioneer twice: origin_civ_number stays 183, contributions increments to 2.
        vault
            .record_pioneer_achievement(
                1,
                "copernicus",
                "日心与偏振揭秘者",
                "LEVEL1_BREAKTHROUGH",
                183,
            )
            .expect("record first");
        vault
            .record_pioneer_achievement(
                1,
                "copernicus",
                "三体不可解见证者",
                "PIVOT_192_PENDULUM",
                192,
            )
            .expect("record second");

        let greeting = vault
            .lookup_pioneer_greeting(1, "copernicus", 195)
            .expect("lookup greeting")
            .expect("greeting exists");
        assert!(greeting.contains("copernicus"));
        assert!(greeting.contains("Civ #183"));
        assert!(greeting.contains("2 项功勋"));
        assert!(greeting.contains("三体不可解见证者"));
        assert!(greeting.contains("Civ #195"));
        assert!(vault
            .lookup_pioneer_greeting(1, "unknown-stranger", 195)
            .expect("lookup unknown")
            .is_none());

        // Epoch Wipe preserves both synchronous-orbit shipyard hulls and Hall of Fame.
        vault
            .record_epoch_wipe(1, 193, 2_100.0, 1.05, 30.0, r#"{"state":"epoch1"}"#)
            .expect("wipe 1");
        let cp_after_wipe = vault.load_checkpoint().expect("cp after wipe");
        assert_eq!(cp_after_wipe.exodus_ships_completed, 420);
        assert!(!cp_after_wipe.exodus_fleet_ignited);
        let pioneers_after_wipe = vault.list_pioneers(1).expect("pioneers after wipe");
        assert_eq!(pioneers_after_wipe.len(), 1);
        assert_eq!(pioneers_after_wipe[0].origin_civ_number, 183);
        assert_eq!(pioneers_after_wipe[0].contributions_count, 2);

        // Complete fleet ignition and verify preservation across another Epoch Wipe.
        vault
            .save_exodus_progress(EXODUS_FLEET_TARGET_SHIPS, true)
            .expect("ignite fleet");
        vault
            .record_epoch_wipe(2, 194, 1_500.0, 0.7, 10.0, r#"{"state":"epoch2"}"#)
            .expect("wipe 2");
        let cp_ignited = vault.load_checkpoint().expect("cp ignited");
        assert_eq!(cp_ignited.exodus_ships_completed, EXODUS_FLEET_TARGET_SHIPS);
        assert!(cp_ignited.exodus_fleet_ignited);

        // Admin reset archives exodus progress + pioneers, then clears both back to Civ #000.
        vault
            .execute_admin_reset(
                &ResetOptions {
                    hard: true,
                    seed_hex: None,
                    keep_relic: false,
                    archive_dir: archive_dir.clone(),
                },
                None,
            )
            .expect("admin reset");

        let archive_text = fs::read_to_string(archive_dir.join("chronicle-season-1.json"))
            .expect("read archive");
        let archive_json: serde_json::Value =
            serde_json::from_str(&archive_text).expect("parse archive");
        assert_eq!(archive_json["exodus_ships_completed"], 1_000);
        assert_eq!(archive_json["exodus_fleet_ignited"], true);
        assert_eq!(archive_json["pioneers"].as_array().unwrap().len(), 1);
        assert_eq!(archive_json["pioneers"][0]["player_handle"], "copernicus");
        assert_eq!(archive_json["pioneers"][0]["contributions_count"], 2);

        let cp_reset = vault.load_checkpoint().expect("cp after reset");
        assert_eq!(cp_reset.season_id, 2);
        assert_eq!(cp_reset.exodus_ships_completed, 0);
        assert!(!cp_reset.exodus_fleet_ignited);
        assert!(vault.list_pioneers(1).expect("s1 pioneers cleared").is_empty());
        assert!(vault.list_pioneers(2).expect("s2 pioneers empty").is_empty());

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn count_monoliths_by_discovery_excludes_destroyed_and_tracks_excavation() {
        let vault = HeritageVault::open_in_memory().expect("open vault");
        let shallow = vault
            .engrave_monolith(1, 0, "east-basin", 1, "Shallow", "p1", 34.0, 108.0)
            .expect("engrave shallow");
        vault
            .engrave_monolith(1, 0, "east-basin", 2, "Medium", "p2", 34.0, 108.5)
            .expect("engrave medium");
        let deep = vault
            .engrave_monolith(1, 0, "east-basin", 5, "Deep", "p3", 34.0, 109.0)
            .expect("engrave deep");

        assert_eq!(
            vault.count_monoliths_by_discovery(1).expect("initial"),
            (3, 0)
        );

        // Epoch wipe re-buries deep strata while shallow and medium stay discovered.
        vault
            .record_epoch_wipe(1, 1, 1_100.0, 0.5, 10.0, r#"{"state":"ok"}"#)
            .expect("wipe");
        assert_eq!(
            vault.count_monoliths_by_discovery(1).expect("post-wipe"),
            (2, 1)
        );

        // Zero-integrity monoliths are excluded from both discovered and unexcavated counts.
        vault
            .conn
            .execute(
                "UPDATE deep_crust_monoliths SET weathering_integrity = 0.0 WHERE id = ?1",
                params![shallow.id],
            )
            .expect("destroy shallow");
        assert_eq!(
            vault
                .count_monoliths_by_discovery(1)
                .expect("after destruction"),
            (1, 1)
        );

        assert!(vault.excavate_monolith(deep.id).expect("excavate deep"));
        assert_eq!(
            vault
                .count_monoliths_by_discovery(1)
                .expect("after excavation"),
            (2, 0)
        );
    }
}
