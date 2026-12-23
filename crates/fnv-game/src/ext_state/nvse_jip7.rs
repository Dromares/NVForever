//! What `nvse_jip7` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;

/// Canonical live session view of an `AMEF` record (or `TempCloneForm` clone of one),
/// combining `SetAmmoEffectTraitNumeric` / `SetAmmoEffectTraitNumericAlt` overrides over
/// the authored ESM record (`Game::ammo_effect_traits`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmmoEffectTraits {
    /// Authored ESM `AMEF` form (identical to the queried id when not a clone).
    pub original: FormId,
    /// 0 Damage Mod, 1 DR Mod, 2 DT Mod, 3 Spread Mod, 4 Weapon Condition Mod,
    /// 5 Fatigue Mod (plus One111 6..=9).
    pub effect_type: u8,
    /// 0 Add, 1 Multiply, 2 Subtract.
    pub operation: u8,
    pub value: f32,
}
