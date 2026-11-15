//! Settings include sizes and colors in the UI and default keybindings.
use core_tetris::TetrisPlayerConfiguration;
use opengl_graphics::OpenGL;
use piston::Key;
use serde::{Deserialize, Serialize};

// Change this to OpenGL::V2_1 if not working.
pub const OPENGL_VERSION: OpenGL = OpenGL::V4_5;

/****************************************/
/*               COLORS                 */
/****************************************/

pub const BG_COLOR: graphics::types::Color = [0.1, 0.1, 0.1, 1.0];

/****************************************/
/*           APP PARAMETERS             */
/****************************************/

pub const FALL_SPEED_DIVIDE: u64 = 50;
pub const FREEZE: u64 = 50;
// not setable in the UI
pub const RESTART_KEYS: [Key; 1] = [Key::R];
pub const PAUSE_KEYS: [Key; 1] = [Key::P];

/// Settings represents parameters that need to be common between players in multiplayer mode.
///
/// To this purpose, it has a send() method.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Settings {
    pub seed: u64,
    pub player_config: TetrisPlayerConfiguration,
}

impl Settings {
    pub fn new(seed: u64) -> Settings {
        let player_config = TetrisPlayerConfiguration::default();

        Settings {
            seed,
            player_config,
        }
    }
}
