pub const SCALE_FACTOR: f64 = 1.0;

// coordinates of the top left corner of the grid
// changing this moves everything in the single-player view except the title
pub const DEFAULT_GRID_X: f64 = 200.0 * SCALE_FACTOR;
pub const DEFAULT_GRID_Y: f64 = 160.0 * SCALE_FACTOR;

pub(super) const GRID_BG_COLOR: graphics::types::Color = [0.3, 0.3, 0.3, 1.0];
pub(super) const GRID_COLOR: graphics::types::Color = [0.8, 0.8, 0.8, 1.0];

pub const BLOCK_SIZE: f64 = 25.0 * SCALE_FACTOR;
pub(super) const TETROMINO_MAX_WIDTH: f64 = 4.0 * BLOCK_SIZE;
pub(super) const TETROMINO_MAX_HEIGHT: f64 = 2.0 * BLOCK_SIZE;
pub(super) const GRID_THICKNESS: f64 = 0.5;

// text
pub const DEFAULT_FONT_SIZE: u32 = (16.0 * SCALE_FACTOR) as u32;
pub const BIGGER_FONT_SIZE: u32 = (22.0 * SCALE_FACTOR) as u32;
pub const DEFAULT_TITLE_Y: f64 = 100.0 * SCALE_FACTOR;
pub const DEFAULT_SCORE_TEXT_Y: f64 = DEFAULT_GRID_Y + 8.0 * BLOCK_SIZE;
