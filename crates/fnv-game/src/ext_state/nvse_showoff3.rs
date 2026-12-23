//! What `nvse_showoff3` and the rules share: plain data, apart from the functions that work
//! on it (#9648).


/// MT19937 (Matsumoto and Nishimura, 1998): the 32-bit Mersenne Twister, the standard
/// C++ library's `std::mt19937` [documented: ISO C++ [rand.predef], its parameters and the
/// check that the 10000th output of a default-constructed one is 4123659995].
#[derive(Debug, Clone)]
pub struct Mt19937 {
    pub(crate) state: Box<[u32; 624]>,
    pub(crate) at: usize,
}

/// One mod's seed: the seed and the generator at its place in the sequence.
#[derive(Debug, Clone)]
pub struct Seeded {
    pub seed: u32,
    pub rng: Mt19937,
}
