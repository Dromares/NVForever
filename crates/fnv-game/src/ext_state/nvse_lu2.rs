//! What `nvse_lu2` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;
use std::collections::HashMap;

/// The map marker flags [documented: xEdit REFR FNAM; GetMapMarkerHidden,
/// GetMapMarkerTravel, SetMapMarkerVisible].
pub const MARKER_VISIBLE: u8 = 1;

pub const MARKER_TRAVEL: u8 = 2;

pub const MARKER_HIDDEN: u8 = 4;

/// This batch's session state (not saved).
#[derive(Debug, Default)]
pub struct State {
    /// SetMapMarkerHidden / Travel / Visible's flags and SetMapMarkerType's types, by
    /// marker reference (`Game::marker_flags`, read by the Pip-Boy's map too).
    pub marker_flags: HashMap<FormId, u8>,
    /// Mask of `MARKER_*` flag bits explicitly set or cleared by a script
    /// (`SetMapMarkerVisible`, `SetMapMarkerTravel`, `SetMapMarkerHidden`), distinct
    /// from the authored `FNAM` bits.
    pub marker_flag_overrides: HashMap<FormId, u8>,
    pub marker_kind: HashMap<FormId, u8>,
    /// SetRadio…'s radio data, by station reference.
    pub radio: HashMap<FormId, fnv_sim::refs::RadioData>,
    /// SetHotkey's health and mod flags of each hotkey's unit (slot 0 is key 1).
    pub hotkey_data: [Option<(f32, u8)>; 8],
}
