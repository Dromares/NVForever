//! What `nvse_leveled` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;

/// One leveled list as the functions see it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LevList {
    pub chance_none: u8,
    pub flags: u8,
    pub global: Option<FormId>,
    /// (level, form, count, condition).
    pub entries: Vec<(u16, FormId, u16, Option<f32>)>,
}
