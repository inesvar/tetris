//! Define `struct` [LocalPlayer].
mod local_player;
mod update_player;

pub use core_tetris::TetrisPlayer;
use rand_pcg::Pcg32;
use tetris_engine::TetrisInputManager;

/// [LocalPlayer] is a wrapper around [TetrisPlayer].
/// [TetrisPlayer] handles deterministic logic, while [TetrisPlayer]
/// additionally handles time and I/O.
pub struct LocalPlayer {
    player_screen: TetrisPlayer,
    keyboard: TetrisInputManager<piston::Key>,
    freeze_frame: u64,
    /// Random generator for the next pieces of tetromino.
    rng: Pcg32,
    /// Random generator for garbage gaps.
    garbage_rng: Pcg32,
}
