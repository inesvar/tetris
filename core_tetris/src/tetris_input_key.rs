/// Agnostic keyboard key.
pub trait TetrisInputKey: Eq + core::hash::Hash + Copy {}

impl<T> TetrisInputKey for T where T: Eq + core::hash::Hash + Copy {}
