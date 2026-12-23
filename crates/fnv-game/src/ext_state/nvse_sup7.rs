//! The state `nvse_sup7` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use crate::game::InstKey;
use fnv_script::vm::XVal;
use fnv_sim::FormId;

#[derive(Debug, Clone, Default)]
pub struct Sup7State {
    pub interps: Vec<Interp>,
    /// SetSUPOnInterpolateFinishEvent's handlers and whether each wants the loops' ends.
    pub handlers: Vec<(XVal, bool)>,
    /// The variables handed over by place (`Host::var_place`), by number.
    pub places: Vec<VarPlace>,
    pub feeds: Vec<BarFeed>,
}

/// A variable a script handed over by place (HudBarSetValueScriptVar), read later.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VarPlace {
    Global(FormId),
    Var(InstKey, u16),
}

/// A bar's value source: the bar's id, the source, iCalculateValueMax and the game time
/// it is next read.
#[derive(Debug, Clone, PartialEq)]
pub struct BarFeed {
    pub bar: u32,
    pub src: BarSource,
    pub of_max: bool,
    pub next: f64,
}

/// One running interpolation.
#[derive(Debug, Clone, PartialEq)]
pub struct Interp {
    pub r: FormId,
    pub node: String,
    pub kind: u8,
    pub start: [f32; 3],
    pub end: [f32; 3],
    /// Seconds one way.
    pub timer: f64,
    /// 0 start to end once; 1 start to end and back once; 2 there and back again and
    /// again; 3 start to end again and again [hypothesis: the modes' category page is
    /// not in the export; the pages' examples: mode 0 "from start to end in 2 seconds",
    /// 1 "from start to end and to start again", 2 "Infinite amount of times … and then
    /// back"; 3 the remaining case].
    pub mode: u8,
    /// The first-person model (the player only). NVForever's mirror has one tree a
    /// reference, the drawn one, so both change it [decision: kept apart for the
    /// searches and the events].
    pub first_person: bool,
    /// Game time it started.
    pub since: f64,
    /// Trait 0: the start value is set again when it ends [documented:
    /// NifBlockInterpolateSetTrait].
    pub reset_at_end: bool,
    /// The loops finished, for the loop events.
    pub loops: u64,
}

/// Where a HUD bar takes its value from.
#[derive(Debug, Clone, PartialEq)]
pub enum BarSource {
    Var(usize),
    Udf { func: XVal, caller: Option<FormId> },
}
