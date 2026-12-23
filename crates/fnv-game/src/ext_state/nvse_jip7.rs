//! What `nvse_jip7` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;
use std::collections::HashMap;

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

/// One climate weather (WLST): the weather, its chance, the global that gates it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClimateWeather {
    pub weather: FormId,
    pub chance: i64,
    pub global: Option<FormId>,
}

/// What this batch keeps for the session (nothing is saved [hypothesis], except where a
/// page says so: SetDamageToArmorMaxPercent "is saved in the game" [documented], kept in
/// the session only for now).
#[derive(Debug, Default)]
pub struct Jip7State {
    /// AddAmmoEffect's and RemoveAmmoEffect's lists, by ammunition (`Game::ammo_effects`).
    pub ammo_effects: HashMap<FormId, Vec<FormId>>,
    /// ClimateAddWeatherType's and ClimateRemoveWeatherType's lists, by climate
    /// (`Game::climate_weathers`).
    pub climate_weathers: HashMap<FormId, Vec<ClimateWeather>>,
    /// SetWeatherTransitionTimeOverride's seconds (`None`: the weathers' own).
    pub weather_transition: Option<f64>,
    /// SetArmorConditionPenalty's multiplier (`None`: the default 1.0).
    pub armor_condition_penalty: Option<f64>,
    /// SetDamageToArmorMaxPercent's share (`None`: not set).
    pub damage_to_armor_max: Option<f64>,
    /// SetImpactDataTraitNumeric 13's flags as set, read back by GetImpactDataTrait 16.
    pub impact_flags: HashMap<FormId, u32>,
}
