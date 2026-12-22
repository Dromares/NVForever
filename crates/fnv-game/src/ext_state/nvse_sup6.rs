//! The state `nvse_sup6` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use std::collections::BTreeMap;

/// The cursor's traits by number: 0 alpha, 1 width, 2 height, 3-5 red, green, blue
/// [documented: GetCursorTrait]. At rest: fully seen, NVForever's arrow's size (`size`)
/// and white, the arrow's own colours [hypothesis].
pub const CURSOR_TRAITS: usize = 6;

/// What batch 6 keeps; the engine reads and fills it.
#[derive(Debug, Clone)]
pub struct SupState {
    pub debug_texts: BTreeMap<String, DebugText>,
    pub cursor: [CursorTrait; CURSOR_TRAITS],
    /// The arrow's size in pixels (the engine writes it once it has the arrow), for the
    /// width and height traits at rest.
    pub cursor_size: (f64, f64),
    pub mouse: Mouse,
    /// FakeMouseMovement's moves this frame, for the engine.
    pub fake_moves: Vec<(f32, f32)>,
    /// The window's size in pixels.
    pub window: (f64, f64),
    /// By font number (index 0 is font 1): the file's line height, which GetFontTrait
    /// gives as both the base and the line height [observed: sup6 fonts].
    pub fonts: Vec<f64>,
    pub lockpick: Option<LockpickView>,
    /// SetBobbyPinHealth's new health, for the engine's menu.
    pub pin_health: Option<f32>,
    /// Seconds the player held the throw of the throwable weapon in hand: from the
    /// attack's press to its release, kept after the throw until the next one
    /// [documented: GetGrenadeTimeHeld's note].
    pub grenade_held: f64,
}

/// A debug text a script put on the screen [documented: DebugTextCreate].
#[derive(Debug, Clone, PartialEq)]
pub struct DebugText {
    /// Its place in the window's pixels from the top left [hypothesis: the page's 100 100
    /// and 600 700 are pixels].
    pub x: f32,
    pub y: f32,
    pub text: String,
    /// The text's size: the height of its letters in pixels, 16 until set
    /// [hypothesis: the page's example sets 20].
    pub zoom: f32,
}

/// One of the cursor's traits and its gradual change [documented: SetCursorTraitGradual,
/// "works similar to SetUIFloatGradual"].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CursorTrait {
    pub value: f64,
    /// start, end, duration, mode and the game time it started.
    pub gradual: Option<(f64, f64, f64, u8, f64)>,
}

/// The mouse as the engine saw it this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mouse {
    /// The pointer's place on the system's screen, in pixels [documented:
    /// GetMousePosition, "system mouse position"]; the engine gives the window's
    /// pixels from the top left, the last place while the pointer is outside it.
    pub pos: (f64, f64),
    /// This frame's movement and the last frame's that moved [documented:
    /// GetMouseMovement, 0 current, 1 last; hypothesis: "last" is the last that moved].
    pub moved: (f64, f64),
    pub last_moved: (f64, f64),
    /// The wheel's notches this frame and the last that turned, as above.
    pub wheel: f64,
    pub last_wheel: f64,
}

/// The lockpick menu as the engine shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LockpickView {
    /// The pin's angle in degrees, 0 left, 90 up, 180 right (`crate::lockpick::Picking::pin`).
    pub angle: f32,
    /// The lock's level, 0 to 100 (the record's), and the player's Lockpick skill.
    pub level: f32,
    pub skill: f32,
    /// The pin's health, 1 new [documented: SetBobbyPinHealth, "will start at 1.0"].
    pub health: f32,
}
