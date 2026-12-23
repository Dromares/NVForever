//! What `nvse_sound` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;
use std::collections::HashMap;

/// A sound recorded for script queries.
#[derive(Debug, Clone, PartialEq)]
pub struct Played {
    pub id: u32,
    pub sound: FormId,
    /// The source reference, if placed at one.
    pub source: Option<FormId>,
    /// The frame it was asked for in.
    pub frame: u64,
    /// When it ends on [`SoundState::clock`]; `None` while the engine has not said, or for a
    /// looping sound.
    pub until: Option<f64>,
    pub looping: bool,
    /// A named animation key tracked for IsSoundPlaying.
    pub anim_key: bool,
    /// The frame StopSound stopped it in.
    pub stopped: Option<u64>,
}

/// This file's session state (not saved).
#[derive(Debug, Default)]
pub struct SoundState {
    pub next_id: u32,
    pub played: Vec<Played>,
    /// Seconds of play since the session began, for the sounds' ends.
    pub clock: f64,
    /// Sounds StopSound stopped, for the engine to take: the SOUN and the id of the last
    /// sound asked for before the stop ([`SoundState::ask`]'s ids rise), so the engine
    /// stops the playings asked for before it, also those of the same frame, and still
    /// plays one asked for after it. So `PlaySound X; StopSound X` in one frame plays
    /// nothing [engineering choice; hypothesis: what the original does with that order in
    /// one frame is not known, docs/spec-notes/audio.md §11.5, observer check 82].
    pub stops: Vec<(FormId, u32)>,
    /// Session `SetSoundFlag` bitmask overrides (and `TempCloneForm` snapshots), by `SOUN`.
    pub flags: HashMap<FormId, u32>,
}
