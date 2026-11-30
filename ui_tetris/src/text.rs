use super::{BIGGER_FONT_SIZE, DEFAULT_FONT_SIZE, DEFAULT_TITLE_Y, SILVER, WINDOW_HALF_WIDTH};
use render_tetris::Text;

pub fn new_title(text: &str) -> Text {
    Text::inner_new(
        text,
        false,
        BIGGER_FONT_SIZE,
        WINDOW_HALF_WIDTH,
        DEFAULT_TITLE_Y,
        SILVER,
    )
}

pub fn new_tetris_app_title() -> Text {
    Text::inner_new(
        "T",
        true,
        DEFAULT_FONT_SIZE,
        WINDOW_HALF_WIDTH,
        DEFAULT_TITLE_Y,
        SILVER,
    )
}
