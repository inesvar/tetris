//! User interface components of the executable.
mod button;
mod constants;
pub mod interactive_widget_manager;
pub mod interactive_widget_managers_creation;
mod key_input;
mod player_config;
mod rectangle;
mod render;
mod string_ending_with_cursor;
mod text;
mod text_input;
mod view;

pub(crate) use constants::*;
pub(crate) use rectangle::Rectangle;
pub(crate) use string_ending_with_cursor::StringEndingWithCursor;

pub use constants::{
    DEFAULT_FONT_SIZE, DEFAULT_SCORE_TEXT_Y, DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH,
    GUEST_PORT, HOST_PORT,
};
pub use graphics::color::SILVER;
pub use player_config::PlayerConfig;
pub use render::RenderTetrisUi;
pub use view::ViewState;
