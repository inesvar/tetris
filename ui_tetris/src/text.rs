use super::{BIGGER_FONT_SIZE, DEFAULT_FONT_SIZE, DEFAULT_TITLE_Y, SILVER, WINDOW_HALF_WIDTH};
use render_tetris::{Position, Text, TextStyle};

pub fn new_title(content: &str) -> Text {
    Text::new(
        String::from(content),
        TextStyle::new(BIGGER_FONT_SIZE, SILVER),
        Position::new(WINDOW_HALF_WIDTH, DEFAULT_TITLE_Y),
    )
}

pub fn new_tetris_app_title() -> Text {
    Text::new(
        String::from("T"),
        TextStyle::with_tetris_font(DEFAULT_FONT_SIZE, SILVER),
        Position::new(WINDOW_HALF_WIDTH, DEFAULT_TITLE_Y),
    )
}
