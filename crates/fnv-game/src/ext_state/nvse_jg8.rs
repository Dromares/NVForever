//! What `nvse_jg8` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

/// The events of this batch's handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ev {
    /// A quest is failed: (quest).
    FailQuest,
    /// An actor loses a limb: (actor, limb).
    LimbGone,
    /// A cell is marked as seen: (cell).
    SeenData,
    /// An actor's processing level changes: (actor, old, new).
    ProcessLevel,
    /// An NPC's actor value changes: (actor, code, old, new).
    NpcActorValue,
    /// A reputation changes: (reputation, axis, value).
    Reputation,
    /// An NPC says a response to the player in the dialogue menu: (text, voice path,
    /// emotion, emotion value, response number).
    NpcResponse,
    /// The player starts sleeping or waiting: (mode).
    SleepWait,
    /// A general subtitle is shown: (speaker, text, topic).
    GeneralSubtitle,
    /// The activation prompt comes up on a reference: (reference).
    Crosshair,
    /// The settings menu closes after a change: ().
    SettingsUpdate,
    /// Keyboard or controller navigation moves a menu's selection: (menu_id).
    KeyboardSelection,
    /// A radio reference gets a sound: (radio, mode).
    RadioPostSound,
    /// An item is taken back in the barter menu: (item, count).
    TakeBackItem,
}
