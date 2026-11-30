use super::{BIGGER_FONT_SIZE, DEFAULT_FONT_SIZE, DEFAULT_TITLE_Y, SILVER, WINDOW_HALF_WIDTH};
use render_tetris::{Text, TextProperties};

pub fn new_title(content: &str) -> Text {
    Text::new(
        String::from(content),
        TextProperties::new(BIGGER_FONT_SIZE, WINDOW_HALF_WIDTH, DEFAULT_TITLE_Y, SILVER),
    )
}

pub fn new_tetris_app_title() -> Text {
    Text::new(
        String::from("T"),
        TextProperties::with_tetris_font(
            DEFAULT_FONT_SIZE,
            WINDOW_HALF_WIDTH,
            DEFAULT_TITLE_Y,
            SILVER,
        ),
    )
}
