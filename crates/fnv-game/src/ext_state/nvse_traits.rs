//! The state `nvse_traits` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use fnv_sim::FormId;
use std::collections::HashMap;

/// The session's trait changes: (form, function family, trait or colour slot) -> value.
#[derive(Debug)]
pub struct TraitState {
    pub values: HashMap<(FormId, u8, i64), f64>,
    pub sources: HashMap<FormId, String>,
    pub ism: HashMap<(FormId, i64), u32>,
    /// Unique per-`Game` instance identity so renderer caches never reuse session trait
    /// state across a restored or recreated `Game`.
    pub instance_id: u64,
    /// Monotonic revision bumped whenever `SetImageSpaceTrait` (`0..=32`) or
    /// `SetWorldspaceImagespace` changes an active image-space override
    /// (`SetCellImageSpace` applies on next cell load and does not bump this revision).
    pub image_space_revision: u64,
    /// Monotonic revision bumped whenever `SetWeatherTraitNumeric` changes a weather fog
    /// trait (`15..=20`: day/night near/far/power).
    pub weather_fog_revision: u64,
    /// Monotonic revision bumped whenever `SetWeatherRGBColor`,
    /// `SetWeatherImageSpaceMod`, or `SetWeatherTransitionTimeOverride` changes a live
    /// weather visual override.
    pub weather_visual_revision: u64,
    /// Monotonic revision bumped whenever a sound's source file (`sources`) or one of its
    /// numeric traits (`SOUND` values) is set: the sound sync rebuilds only when it moved
    /// (#9315).
    pub sound_revision: u64,
}
