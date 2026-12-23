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

/// The owner [`extender_registry`] names for a function the script VM, `Game::ext_call`'s
/// handlers before `nvse::call` or the script compiler (flow statements) answer.
pub const OWNER_SCRIPT: &str = "script";

/// The registry of the implemented extender functions (#7895), checked in as
/// `crates/fnv-game/data/extender_registry.tsv`: every extender name and alias of the
/// function catalogue that reaches a handler, lower case, with its owner (a dispatcher of
/// `nvse::NVSE_DISPATCHERS` by name, `nvse::OWNER_CALL` or [`OWNER_SCRIPT`]). `nvse::call` reads it to
/// go straight to a function's dispatcher. The test `extender_registry` probes every
/// catalogue name (`nvse::probe_handler`) and fails when a listed name no longer reaches its
/// owner, an unlisted one does, or two dispatchers answer one name: removing an
/// implementation needs the list edited in the same change, in view of review.
pub const EXTENDER_REGISTRY_TSV: &str = include_str!("../../data/extender_registry.tsv");

/// [`EXTENDER_REGISTRY_TSV`]'s rows: (name, owner), in the file's (name) order. Lines
/// starting with `#` and blank lines are comments.
pub fn extender_registry() -> &'static [(&'static str, &'static str)] {
    static ROWS: std::sync::OnceLock<Vec<(&'static str, &'static str)>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        EXTENDER_REGISTRY_TSV
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| l.split_once('\t'))
            .collect()
    })
}
