//! What `nvse_itr1` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;
use std::collections::{BTreeMap, BTreeSet};

/// What lasts across a load: the plugin keeps it "in static memory" until the game is
/// restarted [documented: SetFallDamageMult, SetNoWeaponSearch, SetPreventWeaponSwitch].
#[derive(Debug, Clone, Default)]
pub struct ItrKept {
    /// SetFallDamageMult's global multiplier (`None`: 1) and per-actor overrides.
    pub fall_global: Option<f64>,
    pub fall_actors: BTreeMap<FormId, f64>,
    pub no_weapon_search: BTreeSet<FormId>,
    pub prevent_weapon_switch: BTreeSet<FormId>,
}
