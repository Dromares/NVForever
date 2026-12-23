//! The state `nvse_jippp` keeps in `Game`: plain data, apart from the functions that
//! work on it (#9648).

use fnv_sim::FormId;
use std::collections::HashMap;

/// JIP PP LN's session state.
#[derive(Debug, Default)]
pub struct JipppState {
    /// The runtime node lists, by base form or reference.
    pub nodes: HashMap<FormId, Vec<RuntimeNode>>,
    /// Base `WEAP` form whose `AttachModel` entries were last replayed onto `PLAYER_REF`,
    /// so swapping between two weapons that share an attachment NIF still tears down the
    /// previous weapon's instance (`mode = 2`) and spawns a fresh one (`mode = 3`) [design].
    pub(crate) replayed_weapon: Option<FormId>,
    /// Base-`WEAP` `AttachModel` `(target, model)` entries currently replayed onto
    /// `PLAYER_REF`'s drawn weapon hierarchy so unequipping or swapping detaches them
    /// cleanly [design].
    pub(crate) replayed_weapon_attachments: Vec<(String, String)>,
    /// Each replayed attachment's model as `SceneMirror::attach_nodes_now` reads it (suffix,
    /// file key), kept beside [`JipppState::replayed_weapon_attachments`] so a frame in
    /// which nothing changed is told apart without allocating [design].
    pub(crate) replayed_weapon_specs: Vec<Option<(String, String)>>,
    /// How many forms [`JipppState::nodes`] had when all of them were last put in the
    /// mirror's watched set (`None`: not yet, or the lists were replaced). Forms are only
    /// ever added to the lists (`entry().or_default()`; a cleared list keeps its form) except
    /// when a session's lists replace them all ([`JipppState::lists_replaced`]), so a count
    /// that has not changed means no form is new [design].
    pub(crate) watched_forms: Option<usize>,
    /// The drawn forms of a frame, kept to reuse the allocation.
    pub(crate) drawn: Vec<FormId>,
    /// ClampToGround calls, for the engine (which knows the ground) to take.
    pub clamp: Vec<FormId>,
}

/// One entry of a form's runtime node list: an InsertNode or AttachModel call (or an
/// AttachFormModel / CopyRuntimeNodes copy of one) [documented: HasRuntimeNode, "the
/// runtime data created by AttachModel and InsertNode"].
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeNode {
    /// AttachModel's (a model under a node) rather than InsertNode's (a new node).
    pub attached: bool,
    /// The call's `"Target|Name"` (or `"Target|model.nif"`) as given.
    pub spec: String,
    /// The plugin whose script made it (ClearRuntimeNodes clears its caller's only).
    pub plugin: String,
}
