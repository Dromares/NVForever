//! What `nvse_jip8` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;
use std::collections::HashMap;

/// What this batch keeps for the session (nothing is saved [hypothesis]; the
/// SetExcludedCombatActions page says its effect "is reset upon loading a game"
/// [documented]).
#[derive(Debug, Default)]
pub struct Jip8State {
    /// SetExcludedCombatActions' masks, by actor reference.
    pub excluded_combat: HashMap<FormId, u32>,
    /// SetBaseEffectFlag's flags, by base effect (`Game::base_effect_flags`).
    pub base_effect_flags: HashMap<FormId, u32>,
    /// SetBaseEffectScript's scripts, by base effect.
    pub base_effect_scripts: HashMap<FormId, FormId>,
    /// AddBaseEffectListEffect's and RemoveBaseEffectListEffect's lists, by base actor
    /// (`Game::actor_effects`).
    pub actor_effects: HashMap<FormId, Vec<FormId>>,
    /// SetWaterFormEffect's effects, by water (`None`: none) (`Game::water_effect`).
    pub water_effects: HashMap<FormId, Option<FormId>>,
}
