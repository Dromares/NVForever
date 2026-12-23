//! What `nvse_jip3` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

/// The JohnnyGuitar events whose handlers this file keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JgEvent {
    /// Every frame (SetJohnnyOnRenderUpdateEventHandler).
    RenderUpdate,
    /// An actor is killed (SetJohnnyOnDyingEventHandler).
    Dying,
    /// A quest is completed (SetJohnnyOnCompleteQuestEventHandler).
    CompleteQuest,
    /// A challenge is completed (SetJohnnyOnChallengeCompleteEventHandler).
    ChallengeComplete,
}
