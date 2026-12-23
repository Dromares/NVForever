//! The extender functions' state in `Game`, as plain data, apart from the functions that
//! work on it: one module for each `nvse_*` module that keeps state (#9648). `Game` and
//! the rules read these types; the functions stay in the modules they are named after,
//! which show each type under its old path.

pub mod ext_probes;
pub mod nvse;
pub mod nvse_anh;
pub mod nvse_anim;
pub mod nvse_anim_folders;
pub mod nvse_data;
pub mod nvse_gaps;
pub mod nvse_hud;
pub mod nvse_itr1;
pub mod nvse_itr2;
pub mod nvse_jg8;
pub mod nvse_jg_nif;
pub mod nvse_jip10;
pub mod nvse_jip12;
pub mod nvse_jip13;
pub mod nvse_jip2;
pub mod nvse_jip3;
pub mod nvse_jip7;
pub mod nvse_jippp;
pub mod nvse_knvse;
pub mod nvse_leveled;
pub mod nvse_lu2;
pub mod nvse_lu3;
pub mod nvse_nx;
pub mod nvse_one111;
pub mod nvse_other;
pub mod nvse_pp;
pub mod nvse_settings;
pub mod nvse_showoff;
pub mod nvse_small;
pub mod nvse_sup4;
pub mod nvse_sup6;
pub mod nvse_sup7;
pub mod nvse_traits;
pub mod nvse_vheyes;
