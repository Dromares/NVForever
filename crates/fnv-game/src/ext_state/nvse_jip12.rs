//! What `nvse_jip12` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_script::vm::XVal;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use crate::cond::Condition;
use fnv_sim::FormId;

/// ShowTextInputMenu's menu: what the engine draws and how the typing is held.
#[derive(Debug, Clone, PartialEq)]
pub struct TextInput {
    pub callback: XVal,
    pub title: String,
    pub size: (f32, f32),
    pub offset: (f32, f32),
    pub min: usize,
    pub max: usize,
    pub digits_only: bool,
    pub enter_closes: bool,
    /// Current live text of the input box (kept synchronized with `TextEditMenu`'s input
    /// tile while open; updated by `SetTextInputString` and engine typing).
    pub text: String,
    /// SetTextInputString's text, for the engine to take.
    pub set_text: Option<String>,
}

/// A light the engine sees, for GetLightAmountAtPoint: where (game units), its reach and
/// its strength (as the detection round counts it).
pub type PointLight = ([f32; 3], f32, f32);

/// What the engine measures light from (`nvforever::detection`): the base light outdoors
/// in the sun, outdoors in shade, indoors (the cell's ambient), 0 to 1 each, and the lights.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightField {
    pub outdoors: Option<(f32, f32)>,
    pub interior: f32,
    pub lights: Vec<PointLight>,
}

/// The barter menu's trade, as the engine shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct BarterView {
    /// The caps the merchant has to trade with [documented: GetBarterGoldAlt, "the value
    /// displayed on the upper-right corner"].
    pub merchant_caps: i32,
    /// The merchant's container (whose items the player buys) and the player.
    pub stock: FormId,
    /// The items put up: bought from the merchant, sold by the player.
    pub bought: Vec<FormId>,
    pub sold: Vec<FormId>,
    /// The price multipliers shown: buying, selling.
    pub mult: [f32; 2],
}

/// An item menu's list as the engine shows it: each row's index in the menu's whole list,
/// the item, and whether the row is shown (the filter lets it through). No owner: an
/// empty list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MenuList {
    pub owner: Option<FormId>,
    pub rows: Vec<(usize, FormId, bool)>,
}

/// An item menu's filters and lists, left (the player's) and right.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemMenuView {
    pub filter: [u8; 2],
    pub lists: [MenuList; 2],
}

/// A category-filter step applied synchronously by a script click (`ClickMenuButton` /
/// `ClickMenuTile`) on an open `ContainerMenu` (1008) or `BarterMenu` (1053), already
/// reflected in [`Jip12State::item_menus`] / [`Jip12State::item_filters`] and queued for
/// the engine's item-menu model to apply once without double-stepping [design].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingItemFilterStep {
    pub menu: u16,
    /// `0` = player list (`CM_Items*` / `BM_Items*`), `1` = container/merchant list (`CM_Container*` / `BM_Container*`).
    pub side: u8,
    pub delta: i32,
}

/// ShowQuantityMenu's menu.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantityAsk {
    pub callback: XVal,
    pub max: i32,
    pub initial: i32,
}

/// What this batch keeps; all of it for the session [hypothesis: the pages say nothing
/// of saving, but the climate the page's ForceClimate locks is also lost to a load].
#[derive(Debug, Default)]
pub struct Jip12State {
    /// ForceClimate's climate.
    pub forced_climate: Option<FormId>,
    /// SetCurrentClimate's climate, and the worldspace it was set in.
    pub set_climate: Option<(FormId, FormId)>,
    /// SetWindDirection's angle.
    pub wind: Option<f32>,
    /// SetMoonTexture's paths, by phase.
    pub moons: BTreeMap<u8, String>,
    /// TriggerLightningFX asked for a flash.
    pub lightning: bool,
    /// The cells the engine keeps (exterior and interior).
    pub buffered: BTreeSet<FormId>,
    /// The engine has told the buffered cells.
    pub buffered_told: bool,
    pub light: Option<LightField>,
    /// Fast travels since the start, and each script's count at its last ask.
    pub fast_travels: u32,
    pub travels_seen: BTreeMap<(Option<FormId>, Option<FormId>), u32>,
    /// The loaded save's load order differs from this one.
    pub load_order_changed: bool,
    /// TogglePurgeOnUnload's references.
    pub purge: BTreeSet<FormId>,
    /// SetInternalMarker's forms.
    pub internal: BTreeMap<FormId, bool>,
    pub barter: Option<BarterView>,
    /// SetBarterPriceMult's multipliers, buying and selling, for the trade open.
    pub price_mults: [Option<f32>; 2],
    pub item_menus: BTreeMap<u16, ItemMenuView>,
    /// Each item menu's filters when it was last open, kept after it closes.
    pub item_filters: BTreeMap<u16, [u8; 2]>,
    /// Synchronous script-click category steps awaiting engine `MenuModel` application.
    pub pending_filter_steps: Vec<PendingItemFilterStep>,
    /// Counts of queued `By::Script` clicks on item-menu filter controls already applied
    /// synchronously, keyed by `(menu_code, tile)` so tile input does not double-advance.
    pub consumed_script_filter_clicks: Vec<(u16, fnv_ui::TileId, usize)>,
    /// The recipe menu: its category and the recipe highlighted.
    pub recipe_menu: Option<(Option<FormId>, Option<FormId>)>,
    /// AddRecipeCondition's conditions.
    pub recipe_conditions: BTreeMap<FormId, Vec<Condition>>,
    pub text_input: Option<TextInput>,
    pub quantity: Option<QuantityAsk>,
}
