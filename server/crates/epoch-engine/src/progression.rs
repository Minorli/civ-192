//! Canonical three-stage scientific progression ladder of the Three-Body game:
//! `Level1CosmicStructure` -> `Level2MechanicsAndComputation`
//! -> `Pivot192ChaosUnsolvable` -> `Exodus30x30StarArray`.

use protocol_wire::{
    format_civ_label, CalendarForecastSnapshot, CircuitEvalSummary, EpochEventNotice,
    GameProgressionLevel, PerturbationKind,
};

/// Tracks cross-epoch scientific breakthroughs driving game-level transitions.
#[derive(Debug, Clone)]
pub struct ProgressionTracker {
    pub level: GameProgressionLevel,
    pub qin_circuits_executed: u64,
    pub max_qin_soldiers_deployed: u32,
}

impl ProgressionTracker {
    pub fn new(level: GameProgressionLevel) -> Self {
        Self {
            level,
            qin_circuits_executed: 0,
            max_qin_soldiers_deployed: 0,
        }
    }

    /// Evaluates whether a newly engraved deep-crust monolith advances the game progression ladder.
    pub fn evaluate_monolith(
        &mut self,
        title: &str,
        inscription: &str,
        epoch_id: u64,
        civ_number: u64,
        sim_time_years: f64,
    ) -> Option<EpochEventNotice> {
        let combined = format!("{} {}", title, inscription).to_lowercase();
        let civ_label = format_civ_label(civ_number);

        match self.level {
            GameProgressionLevel::Level1CosmicStructure => {
                if is_level1_to_level2_breakthrough(&combined) {
                    self.level = GameProgressionLevel::Level2MechanicsAndComputation;
                    return Some(EpochEventNotice {
                        epoch_id,
                        civ_number,
                        event_code: "PROGRESSION_LEVEL_2".to_string(),
                        headline: format!(
                            "{civ_label} Cosmic Breakthrough: Game Advanced to Level 2"
                        ),
                        detail: "Three-body orbital structure and super-critical flying-star atmospheric polarization confirmed. Civilization enters Level 2: Classical Mechanics & Human-Formation Computation.".to_string(),
                        sim_time_years,
                    });
                }
            }
            GameProgressionLevel::Level2MechanicsAndComputation => {
                if is_pivot_192_chaos_proof(&combined) {
                    self.level = GameProgressionLevel::Pivot192ChaosUnsolvable;
                    return Some(EpochEventNotice {
                        epoch_id,
                        civ_number,
                        event_code: "PROGRESSION_PIVOT_192".to_string(),
                        headline: format!(
                            "{civ_label} Pendulum Proof: Three-Body Chaos Unsolvable"
                        ),
                        detail: "Positive Lyapunov divergence proved mathematically; eternal calendar prediction abandoned. 游戏最终目标变更为：飞向宇宙，寻找新的家园。".to_string(),
                        sim_time_years,
                    });
                }
            }
            GameProgressionLevel::Pivot192ChaosUnsolvable => {
                if is_exodus_star_array_milestone(&combined) {
                    self.level = GameProgressionLevel::Exodus30x30StarArray;
                    return Some(EpochEventNotice {
                        epoch_id,
                        civ_number,
                        event_code: "PROGRESSION_EXODUS_30X30".to_string(),
                        headline: format!(
                            "{civ_label} Expedition: 30x30 Star Array Ignition"
                        ),
                        detail: "1,000 interstellar warships assembled in synchronous orbit as a 30x30 square star array ignite simultaneously into 1,000 miniature suns, departing for a stable single-star system.".to_string(),
                        sim_time_years,
                    });
                }
            }
            GameProgressionLevel::Exodus30x30StarArray => {}
        }

        None
    }

    /// Evaluates scientific milestones recorded by executing a Qin-1 human-formation circuit.
    pub fn evaluate_circuit(
        &mut self,
        summary: &CircuitEvalSummary,
        epoch_id: u64,
        civ_number: u64,
        sim_time_years: f64,
    ) -> Option<EpochEventNotice> {
        self.qin_circuits_executed = self.qin_circuits_executed.saturating_add(1);
        self.max_qin_soldiers_deployed = self.max_qin_soldiers_deployed.max(summary.total_soldiers);

        let fid = summary.formation_id.to_lowercase();
        let civ_label = format_civ_label(civ_number);

        match self.level {
            GameProgressionLevel::Pivot192ChaosUnsolvable
                if is_exodus_star_array_milestone(&fid) =>
            {
                self.level = GameProgressionLevel::Exodus30x30StarArray;
                return Some(EpochEventNotice {
                    epoch_id,
                    civ_number,
                    event_code: "PROGRESSION_EXODUS_30X30".to_string(),
                    headline: format!("{civ_label} Expedition: 30x30 Star Array Ignition"),
                    detail: format!(
                        "Fleet navigation array '{}' ({} flag-soldiers) verified orbital departure solution; 1,000 starships in 30x30 synchronous-orbit square formation ignite into 1,000 miniature suns.",
                        summary.formation_id, summary.total_soldiers
                    ),
                    sim_time_years,
                });
            }
            GameProgressionLevel::Level2MechanicsAndComputation
                if is_pivot_192_chaos_proof(&fid) =>
            {
                self.level = GameProgressionLevel::Pivot192ChaosUnsolvable;
                return Some(EpochEventNotice {
                    epoch_id,
                    civ_number,
                    event_code: "PROGRESSION_PIVOT_192".to_string(),
                    headline: format!(
                        "{civ_label} Qin-1 Divergence Proof: Three-Body Chaos Unsolvable"
                    ),
                    detail: "Human-formation orbital solver confirmed positive Lyapunov exponential divergence. 游戏最终目标变更为：飞向宇宙，寻找新的家园。".to_string(),
                    sim_time_years,
                });
            }
            _ => {}
        }

        None
    }

    /// Evaluates progression triggers tied to megascale monuments or orbital launch impulses.
    pub fn evaluate_perturbation(
        &mut self,
        kind: PerturbationKind,
        intensity_tier: u8,
        epoch_id: u64,
        civ_number: u64,
        sim_time_years: f64,
    ) -> Option<EpochEventNotice> {
        if self.level == GameProgressionLevel::Pivot192ChaosUnsolvable
            && kind == PerturbationKind::MegascaleMonumentImpulse
            && intensity_tier >= 3
        {
            self.level = GameProgressionLevel::Exodus30x30StarArray;
            let civ_label = format_civ_label(civ_number);
            return Some(EpochEventNotice {
                epoch_id,
                civ_number,
                event_code: "PROGRESSION_EXODUS_30X30".to_string(),
                headline: format!("{civ_label} Expedition: 30x30 Star Array Ignition"),
                detail: "Megascale orbital launch impulse completed; 1,000 starships arranged in a 30x30 synchronous-orbit square star array ignite into 1,000 miniature suns.".to_string(),
                sim_time_years,
            });
        }
        None
    }

    /// Evaluates whether a finite-precision (`>= 32`-bit) calendar forecast demonstrates
    /// exponential chaotic divergence (`>= 0.85`), advancing Level 2 into the Civ #192
    /// Giant Pendulum Pivot (`Pivot192ChaosUnsolvable`).
    pub fn evaluate_ephemeris_forecast(
        &mut self,
        forecast: &CalendarForecastSnapshot,
        epoch_id: u64,
        civ_number: u64,
        sim_time_years: f64,
    ) -> Option<EpochEventNotice> {
        if self.level == GameProgressionLevel::Level2MechanicsAndComputation
            && forecast.precision_bits >= 32
            && forecast.chaos_divergence_index >= 0.85
        {
            self.level = GameProgressionLevel::Pivot192ChaosUnsolvable;
            let civ_label = format_civ_label(civ_number);
            return Some(EpochEventNotice {
                epoch_id,
                civ_number,
                event_code: "PROGRESSION_PIVOT_192".to_string(),
                headline: format!(
                    "{civ_label} Giant Pendulum Proof: Three-Body Chaos Unsolvable"
                ),
                detail: format!(
                    "{}-bit ephemeris computation diverged with chaos index {:.2}, confirming positive Lyapunov instability. The Giant Metal Pendulum monument is erected. 游戏最终目标变更为：飞向宇宙，寻找新的家园。",
                    forecast.precision_bits, forecast.chaos_divergence_index
                ),
                sim_time_years,
            });
        }
        None
    }
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn is_level1_to_level2_breakthrough(text: &str) -> bool {
    let has_three_body = contains_any(
        text,
        &[
            "three-body",
            "three body",
            "three suns",
            "tri-solar",
            "trisolar",
            "copernicus",
            "三体",
            "三颗太阳",
            "宇宙橄榄球",
            "哥白尼",
        ],
    );
    let has_flying_star_polarization = contains_any(
        text,
        &[
            "flying star",
            "flying-star",
            "polarization",
            "polarisation",
            "corona",
            "critical radius",
            "飞星",
            "偏振",
            "日冕",
        ],
    );
    has_three_body && has_flying_star_polarization
}

fn is_pivot_192_chaos_proof(text: &str) -> bool {
    contains_any(
        text,
        &[
            "lyapunov",
            "chaos",
            "unsolvable",
            "no analytical solution",
            "no closed-form",
            "pendulum",
            "李雅普诺夫",
            "混沌",
            "不可解",
            "无解",
            "单摆",
        ],
    )
}

fn is_exodus_star_array_milestone(text: &str) -> bool {
    contains_any(
        text,
        &[
            "exodus",
            "expedition",
            "30x30",
            "30 x 30",
            "30×30",
            "star array",
            "starship",
            "1000",
            "1,000",
            "fleet",
            "launch",
            "远征",
            "星阵",
            "千舰",
            "舰队",
            "启航",
        ],
    )
}
