//! What `nvse_data` and the rules share: plain data, apart from the functions that work
//! on it (#9648).

/// Clone ids: from here for a clone that belongs to no plugin (GetSourceModIndex 255);
/// the calling script's (mod index 0 for a runtime script) from [`CLONE_LOCAL`]
/// [observed: TempCloneForm with and without indexToCallingScript].
pub const CLONE_BASE: u32 = 0xFE00_0000;

pub const CLONE_LOCAL: u32 = 0x00FE_0000;

/// A new revision number, never handed out before in this process ([`Game::clones_revision`]).
pub(crate) fn next_revision() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}
