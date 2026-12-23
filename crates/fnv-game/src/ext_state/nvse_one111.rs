//! The state `nvse_one111` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use crate::cond::Condition;
use fnv_sim::FormId;
use std::collections::HashMap;

/// This plugin's session state.
#[derive(Debug, Default)]
pub struct One111State {
    /// Condition lists a script changed: the whole changed list, read instead of the
    /// record's.
    pub lists: HashMap<ListKey, Vec<Condition>>,
    /// The weapons' additional stat vectors: (weapon base, vector type 0–6) -> the pairs
    /// (health 0–1, value), sorted by health [documented: GetWeapAdditionalVectorValue].
    pub vectors: HashMap<(FormId, u8), Vec<(f64, f64)>>,
    /// The hit whose damage event is running (`Game::one111_damage_calc_begin`); `None`
    /// outside one.
    pub damage_calc: Option<DamageCalc>,
}

/// The values of the hit being calculated, as One111's damage events give them
/// [documented: GetOnDamageCalcNumb, GetOnDamageCalcFlag, GetOnDamageCalcRef,
/// GetOnDamageCalcAdditionalNumb]: `numbers` by GetOnDamageCalcNumb's IDs 0–9 (`None` not
/// set), `additional` by GetOnDamageCalcAdditionalNumb's 0–5, `flags` the HitData flags,
/// `refs` source, target, weapon and projectile.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DamageCalc {
    pub numbers: [Option<f64>; 10],
    pub additional: [Option<f64>; 6],
    pub flags: u32,
    pub refs: [Option<FormId>; 4],
}

/// A condition list, by the kind of entity [documented: GetConditionFormOneCount,
/// GetConditionFormTwoCount, GetConditionFormThreeCount]: FormOne a recipe, idle,
/// package or topic info; FormTwo an actor effect's or ingestible's effect, a message's
/// button or a terminal's menu item (`first`); FormThree a quest's (`first` −1) or an
/// objective's target (`first` the objective, `second` the target), a perk's (`first` −1)
/// or a perk entry's condition page (`first` the entry, `second` the page).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListKey {
    One(FormId),
    Two(FormId, i32),
    Three(FormId, i32, i32),
}
