use graphics::types::{Color, FontSize};

#[derive(Clone)]
pub struct TextStyle {
    pub use_tetris_font: bool,
    pub view: graphics::Text,
}

impl TextStyle {
    pub(super) fn inner_new(use_tetris_font: bool, font_size: FontSize, color: Color) -> TextStyle {
        TextStyle {
            use_tetris_font,
            view: graphics::text::Text::new_color(color, font_size),
        }
    }

    pub fn new(font_size: FontSize, color: Color) -> TextStyle {
        TextStyle::inner_new(false, font_size, color)
    }

    pub fn with_tetris_font(font_size: FontSize, color: Color) -> TextStyle {
        TextStyle::inner_new(true, font_size, color)
    }
}
