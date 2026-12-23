//! What `nvse_jip13` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

use fnv_sim::FormId;

/// One body of a reference as the engine tells it (`fnv_phys::script::ScriptBody`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhysBody {
    pub node: Option<String>,
    pub layer: u8,
    pub dynamic: bool,
    /// Game units a second, world axes.
    pub linvel: [f32; 3],
    /// Radians a second, world axes.
    pub angvel: [f32; 3],
    /// Row-major body to world.
    pub rotation: [f32; 9],
    pub mass: f32,
    pub friction: f32,
    pub restitution: f32,
    pub linear_damping: f32,
    pub angular_damping: f32,
    pub inertia: [f32; 3],
}

/// A watched reference's physics as the engine tells it each frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhysView {
    pub bodies: Vec<PhysBody>,
    /// The references its colliders touch.
    pub contacts: Vec<FormId>,
    /// The player could take it with the grab.
    pub grabbable: bool,
    /// An actor's ground: what it stands on (`None`: the terrain) and the ground's
    /// collision material; `None` in the air.
    pub ground: Option<(Option<FormId>, Option<u32>)>,
    /// Its model has a phantom (non-solid) collision shape.
    pub phantom: bool,
}
