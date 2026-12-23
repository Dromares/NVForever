//! The state `nvse_small` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use fnv_script::vm::XVal;
use fnv_sim::FormId;
use std::collections::HashMap;

/// The session state of the plugins of this file.
#[derive(Debug, Default)]
pub struct SmallState {
    /// Loaded application settings are authoritative after engine handoff.
    /// Session-only: a restored Game must be rebound before startup scripts.
    pub(crate) stewie_stat_settings_loaded: bool,
    /// Seconds of play, menus included: each frame's own length added up (the engine
    /// changes `frame_seconds` every frame, so the frame count times it is no clock).
    pub real_seconds: f64,
    /// TTW_CRC32's answers by plugin name (lower case): a plugin does not change during
    /// a session, and FalloutNV.esm is hundreds of megabytes to read again.
    pub crc_cache: HashMap<String, f64>,
    /// CacheUI's SetTileScript: a trait path (lower case) and its UDF, in call order.
    pub tile_scripts: Vec<(String, XVal)>,
    pub frame_loops: Vec<FrameLoop>,
    pub typewriters: Vec<Typewriter>,
    /// Session-only in-memory shims for `GetSmoothIronsightsValue` / `GSIV` and
    /// `SetSmoothIronsightsValue` / `SSIV`, keyed by non-negative integer index.
    /// `SetSmoothIronsightsValue` (`index value`) and alias `GSIV` (`index`) are
    /// [observed: plain-text NVSE UDFs read directly as UTF-8 text — Animated Location
    /// Discovery v1.7 (Nexus Mods `#94822`,
    /// <https://www.nexusmods.com/newvegas/mods/94822>,
    /// `NVSE\user_defined_functions\ALD\PlayAnim.gek`) and Animated Moments v1.3.3
    /// (Nexus Mods `#92752`, <https://www.nexusmods.com/newvegas/mods/92752>,
    /// `NVSE\user_defined_functions\AnimatedMoments\PlayAnim.gek`); plain-text `.gek`
    /// UDFs only (no compiled `SCDA` opcode matching used, `command_opcodes.json`
    /// unchanged, no script lines copied, and no plugin DLL or source was consulted)].
    /// Symmetric `GetSmoothIronsightsValue` and `SSIV` (neither invoked in those UDFs)
    /// are [hypothesis]. Session-only in-memory map, `0.0` default when unset, and
    /// setter returning `1` (leaving unmodded sessions unchanged) are [design]
    /// (NVForever's own session-only shim; #6753).
    pub smooth_ironsights_values: HashMap<i32, f64>,
    /// Session-only in-memory shims for New Vegas Reloaded settings
    /// (`NVRGetSetting`, `NVRSetSetting`, `NVRSetSettingS`), keyed by lower-cased
    /// `(section, key)`. All three names and their `section key [value]` arguments are
    /// [observed: read from `SCTX` (script source text) of `Cartographer.esp` `SCPT`
    /// `CRTNVRSwapper` (`0x0100A533`) in Cartographer v1.2.1 (Nexus Mods `#88451`,
    /// <https://www.nexusmods.com/newvegas/mods/88451>) via
    /// `fnvtool esm decode --schema schemas/fnv --edid CRTNVRSwapper Cartographer.esp`;
    /// no script lines copied and New Vegas Reloaded's DLL and source were not
    /// consulted]. Session-only in-memory storage, `0.0` / `""` defaults when unset,
    /// and setters returning `1` (with `IsPluginInstalled "NewVegasReloaded"` and
    /// `GetCommandOpcode` staying `0`) are [design] (NVForever's own fallback shim,
    /// not claiming NVR parity; #6754).
    pub nvr_float_settings: HashMap<(String, String), f64>,
    pub nvr_string_settings: HashMap<(String, String), String>,
    /// SetFOVRatio's `current fov` and `strength`, read by the engine's aiming field of
    /// view (`Combat::sight_fov_with`; #9194).
    pub fov_ratio: Option<(f64, f64)>,
    /// Command Extender's switches, for the engine's menus and muzzle flashes. The
    /// menus read the first two (nvf-play `crate::menu::sync_ext_switches`, #9207).
    pub container_transfer_off: bool,
    pub quantity_suffix_off: bool,
    pub muzzle_lights_off: bool,
    /// Overcharge: SetOCSettings's values by trait 1-12, SetOCWeaponState's by (actor,
    /// weapon, trait 1-19).
    pub oc_settings: HashMap<u8, f64>,
    pub oc_state: HashMap<(FormId, FormId, u8), f64>,
    /// yUI's ySI traits: a form's sorting tag and icon by tag (or by form when untagged).
    pub ysi_tag: HashMap<FormId, String>,
    pub ysi_icon_by_tag: HashMap<String, String>,
    pub ysi_icon: HashMap<FormId, String>,
    /// TTW_EnableRadioFix: radios are received in child worldspaces too (the engine's
    /// radio reads it). Not saved: TTW's handler script sets it again on every load, beside
    /// INI settings that last a session [observed: TaleOfTwoWastelands.esm
    /// TTWGenericHandlerScript, `TTW_EnableRadioFix 1` next to SetNumericINISetting].
    pub ttw_radio_fix: bool,
    /// `ManOnFireNVSE.ini` cached configuration and per-actor exposure accumulator
    /// (`crate::man_on_fire`).
    pub man_on_fire: crate::man_on_fire::ManOnFireState,
}

/// CacheUI's SetFrameControllerLoop callback.
#[derive(Debug, Clone)]
pub struct FrameLoop {
    pub func: XVal,
    pub interval: f64,
    pub frames: u64,
    /// Seconds left before the next call is put on the frame delay.
    pub left: f64,
    /// Frames at which a call is due.
    pub due: Vec<u64>,
}

/// A typewriter animation on a tile (CacheUI's SetUITypewriter).
#[derive(Debug, Clone)]
pub struct Typewriter {
    /// The tile's path, the parent of the `_TSn` and `_TAn` traits.
    pub tile: String,
    /// The order the letters come in: `rank[i]` is letter i's place, 0 first.
    pub rank: Vec<usize>,
    pub start: f64,
    pub duration: f64,
    pub fade: f64,
    /// Modes 1, 3 and 6: in, then out again.
    pub out: bool,
    /// Modes 5 and 6 inverted: the letters fade out (then in).
    pub reverse_alpha: bool,
}
