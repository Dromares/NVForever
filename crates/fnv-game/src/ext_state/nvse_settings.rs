//! The state `nvse_settings` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use std::collections::HashMap;

/// The INI settings, by lower-case "name:category", read on first use.
#[derive(Debug, Default, Clone)]
pub struct IniState {
    pub(crate) values: Option<HashMap<String, String>>,
}
