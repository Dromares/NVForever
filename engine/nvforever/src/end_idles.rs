//! Which of a package's end idles play out before the actor's next package walks it away
//! (#9506, docs/spec-notes/idles.md §15.1), and what lets one go early.
//!
//! An idle that poses its actor's legs ends as soon as the actor has somewhere to go
//! (`idles.rs`) [design: owner 2026-10-31]. A package's end idle is asked for in the very
//! moment the package is over, so the next package's walk cut it every time: Dad's death
//! at Project Purity 0.57 s in [observed: report R-NXC7T555's log]. Two kinds are left to
//! play out ([`PlaysOut`]); every other idle keeps the owner's rule.

use fnv_actor::idle_play::IdlePlay;
use fnv_game::idles::IdleSource;

/// The longest clip, seconds, that is played out [design: Dad's death is 8 s, Colonel
/// Autumn's 10 s (#9506)].
const LONGEST_SECONDS: f32 = 15.0;

/// How long the last pose is held once it is reached, seconds; then the actor gets up and
/// goes where its package wants it [design: Dad's timer kills him 6.7 s after he reaches
/// it (#9506), and nobody may lie there for good].
pub const POSE_HOLD_SECONDS: f32 = 15.0;

/// How a package's end idle plays out though its actor has somewhere to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaysOut {
    /// Its clip once, to its end: the package is Must Complete [documented: GECK wiki,
    /// Category:Packages, "On End idle will finish playing before starting the next
    /// package"].
    Once,
    /// To the pose its clip ends in (`IdleKeys::ends_in_pose`), held for
    /// [`POSE_HOLD_SECONDS`] [design: an exception to the owner's rule of 2026-10-31,
    /// docs/owner-review.md; what the original does: observer check
    /// 9506-package-end-idle-walk].
    ToPose,
}

impl PlaysOut {
    /// How `play` plays out, asked for by `source` (a package that is Must Complete when
    /// `must_complete`); `None`: the actor breaks out of it to walk, as out of any idle.
    /// Only a package's end idle no longer than [`LONGEST_SECONDS`] does; one that repeats
    /// a movement does not, nor one of a package that is not Must Complete unless it ends
    /// in a pose.
    pub fn of(source: IdleSource, must_complete: bool, play: &IdlePlay) -> Option<PlaysOut> {
        if source != IdleSource::PackageEnd || play.keys.length > LONGEST_SECONDS {
            None
        } else if play.keys.ends_in_pose() {
            Some(PlaysOut::ToPose)
        } else {
            (must_complete && play.once()).then_some(PlaysOut::Once)
        }
    }
}

/// What may have befallen an actor whose end idle plays out. (Its death is not here: the
/// body falls from the pose, `deaths.rs`.)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Befell {
    /// A script disabled it.
    pub disabled: bool,
    /// A script put it somewhere else.
    pub moved: bool,
    /// It is alerted, fights (or flees from a fight) or searches.
    pub fights: bool,
    /// It was hit.
    pub hit: bool,
    /// It is in a conversation, with the player or another actor. (A line it says by
    /// itself is none: Dad may speak as he lies there.)
    pub talks: bool,
}

impl Befell {
    /// Why its idle is let go, if it is [design].
    pub fn lets_go(&self) -> Option<&'static str> {
        [(self.disabled, "it is disabled"), (self.moved, "it was moved"), (self.fights, "it is alerted or fights"), (self.hit, "it was hit"), (self.talks, "it is talked to")]
            .into_iter()
            .find_map(|(is, why)| is.then_some(why))
    }
}

#[cfg(test)]
#[path = "end_idles_tests.rs"]
mod tests;
