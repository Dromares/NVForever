//! What `nvse_unlisted` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use fnv_sim::FormId;

/// What these commands keep for the session.
#[derive(Debug, Default)]
pub struct UnlistedState {
    /// LockEquipment 1's actors (a script's EquipItem and UnequipItem still work, §2.2).
    pub locked_equipment: BTreeSet<FormId>,
    /// SetTeammateUsingAmmo 0's actors (every actor reads 1 until set).
    pub no_ammo: BTreeSet<FormId>,
    /// ToggleDetectionFix, ToggleIgnoreLockedDoors and DisableScriptedActivate's
    /// switches, by reference (kept for the session; no effect is built, §4).
    pub detection_fix: BTreeSet<FormId>,
    pub ignore_locked_doors: BTreeSet<FormId>,
    pub no_scripted_activate: BTreeSet<FormId>,
    /// AttachLight's lights, by reference and lower-case node: the light and the node
    /// the mirror holds it as.
    pub lights: BTreeMap<(FormId, String), (FormId, String)>,
    /// Transient one-shot `RefreshAnimData` requests for the engine's animation consumers
    /// (not saved) [design].
    pub anim_refreshes: BTreeSet<FormId>,
}
