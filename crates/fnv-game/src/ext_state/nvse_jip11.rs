//! What `nvse_jip11` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use fnv_sim::FormId;

/// What this batch keeps, for the session [hypothesis: JIP's base-form changes are not
/// saved; the pages say nothing].
#[derive(Debug, Default)]
pub struct Jip11State {
    /// ForceActorDetectionValue: the actor's value, and whether it is a modifier.
    pub forced_detection: BTreeMap<FormId, (f64, bool)>,
    /// The light level at each actor the last detection round measured (0-100).
    pub light: BTreeMap<FormId, f64>,
    /// The player's breath left, seconds, and whether under water (the engine writes it).
    pub player_breath: Option<(f32, bool)>,
    /// SetActorDiveBreath's seconds, for the engine to take.
    pub set_breath: Option<f32>,
    /// ResetFallTime's actors, for the engine to take.
    pub fall_resets: BTreeSet<FormId>,
    /// Engine-reported remaining fall time in seconds, by actor (GetFallTimeRemaining).
    pub fall_time_remaining: BTreeMap<FormId, f32>,
    /// SetActorUnarmedEffect's effects, by the actor base that supplies its effects.
    pub unarmed: BTreeMap<FormId, FormId>,
    /// RemoveNthEffect's removed entries, by magic item: record indices.
    pub removed_effects: BTreeMap<FormId, BTreeSet<usize>>,
    /// Whether the last hit on each actor got through its DT (GetArmourPenetrated).
    pub penetrated: BTreeMap<FormId, bool>,
    /// SetBaseFactionRank's ranks, by (the base that supplies the factions, faction).
    pub base_ranks: BTreeMap<(FormId, FormId), i8>,
    /// SetHardcoreStageEffect's effects, by stage record (`None`: no effect).
    pub stage_effects: BTreeMap<FormId, Option<FormId>>,
    /// SetConditionDamagePenalty's multiplier.
    pub condition_penalty: Option<f32>,
    /// [design] Active Project Nevada gameplay override, independent of JIP readback.
    pub pn_condition_penalty: Option<f32>,
}
