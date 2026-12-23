//! What `nvse_jip10` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_script::vm::XVal;
use fnv_sim::FormId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The first variable index AddScriptVariable gives: past any script's own (the indices
/// are a u16 and scripts declare far fewer) [hypothesis: the original's numbering is its
/// own; scripts reach the variables only by name].
pub const ADDED_VAR_BASE: u16 = 0x8000;

/// The part of `nvse_jip10::Jip10State` a save keeps (`GameSnapshot::jip10`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Jip10Saved {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub added_vars: BTreeMap<FormId, Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<FormId, BTreeMap<u8, BTreeMap<u8, XVal>>>,
}

impl Jip10Saved {
    pub fn is_empty(&self) -> bool {
        self.added_vars.is_empty() && self.extra.is_empty()
    }
}
