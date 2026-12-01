//! Defines `trait` [RenderTetrisPlayer] and `enum` [RunningState].

use super::{Position, TetrisColor, TetrisGrid, TetrisPlayer, Tetromino};

/// State of the game.
///
/// Can be used to customize [TetrisPlayer] rendering through [RenderTetrisPlayer] functions.
#[allow(missing_docs)]
#[derive(PartialEq, Clone, Copy, Default)]
pub enum RunningState {
    #[default]
    NotRunning,
    Running,
    Paused,
    Starting,
}

/// Rendering a [TetrisPlayer].
///
/// All methods have default implementations except `render_tetris_block`.
/// However `display_hold_queue` and `display_next_queue` have empty default
/// implementations: except in the case of a minimal implementation, it's
/// recommended to provide a custom implementation.
///
/// In order to display the [TetrisPlayer::score], you might want to implement
/// a `render_text` method.
#[allow(missing_docs)]
pub trait RenderTetrisPlayer {
    fn display_player(&mut self, player: &TetrisPlayer, state: RunningState, _game_clock: f64) {
        self.render_tetris_grid(player.grid());
        self.render_tetromino_in_play(player, state);
        self.render_hold_queue(player);
        self.render_next_queue(player);
        self.render_garbage_queue(player);
    }

    fn render_hold_queue(&mut self, _player: &TetrisPlayer) {}
    fn render_next_queue(&mut self, _player: &TetrisPlayer) {}
    fn render_garbage_queue(&mut self, _player: &TetrisPlayer) {}

    fn render_tetromino_in_play(&mut self, player: &TetrisPlayer, _state: RunningState) {
        self.render_tetromino(player.tetromino_in_play());
    }

    fn render_tetris_grid(&mut self, grid: &TetrisGrid) {
        for position in grid.positions() {
            if let Some(tetris_color) = grid[&position] {
                self.render_tetris_block(&position, tetris_color);
            }
        }
    }
    fn render_tetromino(&mut self, tetromino: &Tetromino) {
        for block in tetromino.blocks() {
            self.render_tetris_block(block, tetromino.color());
        }
    }
    fn render_ghost_tetromino(&mut self, _tetromino: &Tetromino) {}
    fn render_tetris_block(&mut self, position: &Position, tetris_color: TetrisColor);
}
