//! What `nvse_lu2` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

/// The map marker flags [documented: xEdit REFR FNAM; GetMapMarkerHidden,
/// GetMapMarkerTravel, SetMapMarkerVisible].
pub const MARKER_VISIBLE: u8 = 1;

pub const MARKER_TRAVEL: u8 = 2;

pub const MARKER_HIDDEN: u8 = 4;
