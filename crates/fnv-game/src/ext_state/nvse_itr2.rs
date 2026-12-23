//! What `nvse_itr2` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

/// A temporary NIF effect at a position and normal in game space.
#[derive(Debug, Clone, PartialEq)]
pub struct TempParticleRequest {
    pub nif_path: String,
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub scale: f32,
    pub duration: f32,
}
