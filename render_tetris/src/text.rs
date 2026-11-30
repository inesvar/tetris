use super::{Position, TextStyle};
use super::{BIGGER_FONT_SIZE, DEFAULT_FONT_SIZE, DEFAULT_TITLE_Y};
use graphics::color::SILVER;

#[derive(Clone)]
pub struct Text {
    pub content: String,
    pub visual: TextStyle,
    pub center: Position,
}

impl Text {
    pub fn new(content: String, visual: TextStyle, center: Position) -> Self {
        Self {
            content,
            visual,
            center,
        }
    }

    pub fn new_title(content: &str) -> Self {
        Self::new(
            String::from(content),
            TextStyle::new(BIGGER_FONT_SIZE, SILVER),
            Position::new(0.0, DEFAULT_TITLE_Y),
        )
    }

    pub fn new_tetris_app_title() -> Self {
        Self::new(
            String::from("T"),
            TextStyle::with_tetris_font(DEFAULT_FONT_SIZE, SILVER),
            Position::new(0.0, DEFAULT_TITLE_Y),
        )
    }
}
