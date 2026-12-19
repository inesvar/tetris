//! Implement `trait` [RenderTetrisPlayer] for [Piston2dOpenGlRenderer].
use crate::{Rectangle, GRID_BG_COLOR, GRID_COLOR, GRID_THICKNESS};

use super::Position as FloatingPosition;
use super::{Piston2dOpenGlRenderer, RenderBasicShapes};
use super::{
    BLOCK_SIZE, DEFAULT_GRID_X, DEFAULT_GRID_Y, TETROMINO_MAX_HEIGHT, TETROMINO_MAX_WIDTH,
};
use core_tetris::Tetromino;
use core_tetris::{
    render::{RenderTetrisPlayer, RunningState},
    Position, TetrisColor, TetrisGrid, TetrisPlayer,
};
use graphics::types::Scalar;
use graphics::{rectangle, Image, Transformed};

impl RenderTetrisPlayer for Piston2dOpenGlRenderer<'_> {
    fn display_player(&mut self, player: &TetrisPlayer, state: RunningState, game_clock: f64) {
        let old_transform = self.transform;
        let grid_transform = self.transform.trans(DEFAULT_GRID_X, DEFAULT_GRID_Y);
        self.transform = grid_transform;

        self.render_tetris_grid(player.grid());
        if state == RunningState::Starting {
            self.display_starting_countdown(player, game_clock);
        }
        self.render_tetromino_in_play(player, state);
        self.render_hold_queue(player);
        self.render_next_queue(player);
        self.render_garbage_queue(player);

        self.transform = old_transform;
    }

    fn render_tetris_grid(&mut self, grid: &TetrisGrid) {
        self.render_rectangle(get_grid_matrix_rectangle(grid), GRID_BG_COLOR);
        self.render_rectangle_border(get_grid_matrix_rectangle(grid), GRID_COLOR, GRID_THICKNESS);

        for position in grid.positions() {
            if let Some(tetris_color) = grid[&position] {
                self.render_tetris_block(&position, tetris_color);
            }
        }
    }

    fn render_tetromino_in_play(&mut self, player: &TetrisPlayer, state: RunningState) {
        let tetromino = player.tetromino_in_play();

        if state == RunningState::Running {
            self.render_tetromino(tetromino);
            self.render_ghost_tetromino(&player.get_ghost_tetromino());
        } else if (self.elapsed_secs * 2.0) % 2.0 < 1.0 {
            self.render_tetromino(tetromino);
        }
    }

    fn render_ghost_tetromino(&mut self, tetromino: &Tetromino) {
        let old_draw_state = self.draw_state;
        self.draw_state = self.draw_state.blend(graphics::draw_state::Blend::Multiply);
        self.render_tetromino(tetromino);
        self.draw_state = old_draw_state;
    }

    /// Helper to render a tetris block at `position` with `tetris_color`.
    fn render_tetris_block(&mut self, position: &Position, tetris_color: TetrisColor) {
        let dims = rectangle::square(
            position.x() as Scalar * BLOCK_SIZE,
            position.y() as Scalar * BLOCK_SIZE,
            BLOCK_SIZE,
        );

        Image::new().rect(dims).draw(
            self.assets.texture_for(&tetris_color),
            &self.draw_state,
            self.transform,
            &mut self.gl,
        );
    }

    fn render_hold_queue(&mut self, player: &TetrisPlayer) {
        // drawing a border for the hold piece
        let old_transform = self.transform;
        self.transform = self.transform.trans(
            -(tetromino_box_width() + BLOCK_SIZE),
            hidden_height(player.grid()),
        );
        let dims: Rectangle = Rectangle::new(
            FloatingPosition::new(0.0, 0.0),
            FloatingPosition::new(tetromino_box_width(), tetromino_box_height(1)),
        );

        self.render_rectangle(dims, GRID_BG_COLOR);
        self.render_rectangle_border(dims, GRID_COLOR, GRID_THICKNESS);

        // drawing the hold piece
        if let Some(saved) = player.hold_queue() {
            self.transform = self.transform.trans(BLOCK_SIZE, BLOCK_SIZE);
            self.render_tetromino(saved);
        }

        self.transform = old_transform;
    }

    fn render_next_queue(&mut self, player: &TetrisPlayer) {
        let Some(next_queue) = player.next_queue() else {
            return;
        };
        // drawing a border for the fifo of next pieces
        let old_transform = self.transform;

        self.transform = self.transform.trans(
            total_width(player.grid()) + BLOCK_SIZE,
            hidden_height(player.grid()),
        );

        let dims: Rectangle = Rectangle::new(
            FloatingPosition::new(0.0, 0.0),
            FloatingPosition::new(
                tetromino_box_width(),
                tetromino_box_height(next_queue.size()),
            ),
        );

        self.render_rectangle(dims, GRID_BG_COLOR);
        self.render_rectangle_border(dims, GRID_COLOR, GRID_THICKNESS);

        self.transform = self.transform.trans(BLOCK_SIZE, BLOCK_SIZE);
        // drawing the next pieces
        for i in 0..next_queue.size() {
            if let Some(tetromino) = next_queue.get(i) {
                self.render_tetromino(tetromino);
            }
            self.transform = self.transform.trans(0.0, BLOCK_SIZE + TETROMINO_MAX_HEIGHT);
        }

        self.transform = old_transform;
    }

    fn render_garbage_queue(&mut self, player: &TetrisPlayer) {
        if let Some(bottom_left_corner) = player.grid().positions().next() {
            for i in 0..player.received_garbage() {
                let position = bottom_left_corner - Position::new(1, i as i32);
                self.render_tetris_block(&position, TetrisColor::Red);
            }
        }
    }
}

fn tetromino_box_width() -> f64 {
    BLOCK_SIZE + BLOCK_SIZE + TETROMINO_MAX_WIDTH
}

fn tetromino_box_height(nb_tetrominos: usize) -> f64 {
    BLOCK_SIZE + (BLOCK_SIZE + TETROMINO_MAX_HEIGHT) * nb_tetrominos as f64
}

fn get_grid_matrix_rectangle(grid: &TetrisGrid) -> Rectangle {
    Rectangle::new(
        FloatingPosition::new(0.0, hidden_height(grid)),
        FloatingPosition::new(total_width(grid), visible_height(grid)),
    )
}

fn total_width(grid: &TetrisGrid) -> f64 {
    grid.nb_columns_i32() as f64 * BLOCK_SIZE
}

fn visible_height(grid: &TetrisGrid) -> f64 {
    grid.nb_matrix_rows_i32() as f64 * BLOCK_SIZE
}

fn hidden_height(_grid: &TetrisGrid) -> f64 {
    2.0 * BLOCK_SIZE
}
