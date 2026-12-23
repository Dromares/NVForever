//! The state `nvse` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use fnv_script::vm::XVal;
use fnv_sim::FormId;

/// Wrapper around the session `field_overrides` map that also indexes weapon-model keys
/// (`MODL/`, `WNAM/`, `MWD1/`–`MWD7/`, `WNM1/`–`WNM7/`) and caches [`Game::weapon_model_stamp`]
/// so per-frame renderer polls stay O(1) instead of scanning or hashing overrides every
/// frame [design].
pub(crate) struct FieldOverrides {
    pub(crate) map: std::collections::HashMap<(FormId, String), XVal>,
    pub(crate) weapon_model_keys: std::collections::HashSet<(FormId, String)>,
    pub(crate) weapon_model_stamp_dirty: std::sync::atomic::AtomicBool,
    pub(crate) weapon_model_stamp_cache: std::sync::atomic::AtomicU64,
    /// [`next_revision`] at the last insert or removal of a weapon-model key; 0 before any.
    pub(crate) weapon_model_rev: u64,
}
