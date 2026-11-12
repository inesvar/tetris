/// Agnostic keyboard key.
pub trait TetrisInputKey: Eq + std::hash::Hash + Copy {}

impl<T> TetrisInputKey for T where T: Eq + std::hash::Hash + Copy {}
