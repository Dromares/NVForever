//! What `nvse_jip10` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_script::vm::XVal;
use fnv_sim::FormId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// The first variable index AddScriptVariable gives: past any script's own (the indices
/// are a u16 and scripts declare far fewer) [hypothesis: the original's numbering is its
/// own; scripts reach the variables only by name].
pub const ADDED_VAR_BASE: u16 = 0x8000;

/// The part of `nvse_jip10::Jip10State` a save keeps (`GameSnapshot::jip10`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Jip10Saved {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub added_vars: BTreeMap<FormId, Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<FormId, BTreeMap<u8, BTreeMap<u8, XVal>>>,
}

impl Jip10Saved {
    pub fn is_empty(&self) -> bool {
        self.added_vars.is_empty() && self.extra.is_empty()
    }
}

/// What this batch keeps. `added_vars` and `extra` are saved with the game
/// [documented: AddScriptVariable, "saved with the game"; Extra Data Functions (JIP), "saved
/// in the game and persists with the reference"]; the rest lasts the session
/// [documented: AddRefMapMarker's markers are removed on load; hypothesis for the others].
#[derive(Debug, Default)]
pub struct Jip10State {
    /// SetObjectiveText's texts, by (quest, objective).
    pub objective_texts: BTreeMap<(FormId, i32), String>,
    /// The objectives' target lists Add/Remove/SetObjectiveNthTarget changed.
    pub objective_targets: BTreeMap<(FormId, i32), Vec<FormId>>,
    /// AddScriptVariable's names, by script, in the order added (index
    /// `ADDED_VAR_BASE + place`); a removed one leaves an empty name so the others keep
    /// their indices.
    pub added_vars: BTreeMap<FormId, Vec<String>>,
    /// SetScriptDisabled's scripts.
    pub disabled_scripts: BTreeSet<FormId>,
    /// SetScriptEventDisabled's blocks, by reference or base form: the block codes.
    pub disabled_events: BTreeMap<FormId, BTreeSet<u16>>,
    /// FakeScriptEvent is running a block: the disabled blocks run [documented: "not
    /// affected by SetScriptEventDisabled"].
    pub faking: bool,
    /// SetRefExtraData's values: reference -> owning mod index -> slot 0-19 -> value.
    pub extra: BTreeMap<FormId, BTreeMap<u8, BTreeMap<u8, XVal>>>,
    /// AddRefMapMarker's references, for the map.
    pub map_markers: BTreeSet<FormId>,
}
