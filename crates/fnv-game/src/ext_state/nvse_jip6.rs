//! What `nvse_jip6` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use crate::data::DestructionDef;
use fnv_sim::FormId;
use std::collections::HashMap;
use std::collections::HashSet;

/// What this batch keeps for the session (none of it is saved: AddDestructionStage's
/// "the changes will not be saved with the game" [documented]; the rest [hypothesis]).
#[derive(Debug, Default)]
pub struct Jip6State {
    /// Destruction data a setter changed, whole, by base form (`Game::destruction`).
    /// Carried across same-run loads via `Game::take_session` / `put_session`, not saved.
    pub destruction: HashMap<FormId, DestructionDef>,
    /// A creature's model list with each model on or off (ToggleCreatureModel), by base.
    pub creature_models: HashMap<FormId, Vec<(String, bool)>>,
    /// `crate::nvse::next_revision` at the last change of `creature_models`; 0 before any.
    /// Whatever changes `creature_models` sets it ([`Game::creature_model_stamp`]).
    pub creature_models_rev: u64,
    /// Messages SetMessageDisabled turned off.
    pub disabled_messages: HashSet<FormId>,
    /// ToggleCraftingMessages 0.
    pub crafting_messages_off: bool,
}
