//! Define `struct` [LocalPlayer].
mod key_lookup;
mod local_player;
mod tetris_input_manager;
mod update_player;

use self::tetris_input_manager::PistonInputManager;
pub use core_tetris::TetrisPlayer;
use rand_pcg::Pcg32;

/// [LocalPlayer] is a wrapper around [TetrisPlayer].
/// [TetrisPlayer] handles deterministic logic, while [TetrisPlayer]
/// additionally handles time and I/O.
pub struct LocalPlayer {
    player_screen: TetrisPlayer,
    keyboard: PistonInputManager,
    freeze_frame: u64,
    /// Random generator for the next pieces of tetromino.
    rng: Pcg32,
    /// Random generator for garbage gaps.
    garbage_rng: Pcg32,
}
