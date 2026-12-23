//! What `nvse_jip12` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_script::vm::XVal;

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
