//! The state `nvse_nx` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use fnv_sim::FormId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Every reference's NX variables, saved: they "are persistent across game sessions"
/// [documented: Category:Functions (NX)].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NxVars(pub BTreeMap<FormId, NxRef>);

/// A reference's NX variables. "Keys for each type must be unique, although alternative
/// types may share the same key"; "Keys are case insensitive" [documented: Category:
/// Functions (NX)].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NxRef {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fl: NxMap<f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fo: NxMap<FormId>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub st: NxMap<String>,
}

/// One kind of NX variable on one reference: lower-cased key -> the key as given and the
/// value.
pub type NxMap<T> = BTreeMap<String, NxVar<T>>;

/// One NX variable. Saved as named fields, not a pair: a save loaded without a form's
/// plugin moves a field's FormID to the gone slot (`GameSnapshot::drop_gone` then drops
/// the variable), where a pair would lose the element and fail to read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NxVar<T> {
    pub key: String,
    pub value: T,
}
