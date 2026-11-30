use graphics::types::{Color, FontSize, Scalar};

#[derive(Clone)]
pub struct Text {
    pub center_x: Scalar,
    pub center_y: Scalar,
    pub content: String,
    pub use_tetris_font: bool,
    pub view: graphics::Text,
}

impl Text {
    pub(super) fn inner_new(
        text: &str,
        use_tetris_font: bool,
        font_size: FontSize,
        center_x: Scalar,
        center_y: Scalar,
        color: Color,
    ) -> Text {
        let content = String::from(text);
        Text {
            center_x,
            center_y,
            content,
            use_tetris_font,
            view: graphics::text::Text::new_color(color, font_size),
        }
    }

    pub fn new(text: &str, font_size: FontSize, x: Scalar, y: Scalar, color: Color) -> Text {
        Text::inner_new(text, false, font_size, x, y, color)
    }

    pub fn with_tetris_font(
        text: &str,
        font_size: FontSize,
        x: Scalar,
        y: Scalar,
        color: Color,
    ) -> Text {
        Text::inner_new(text, true, font_size, x, y, color)
    }

    pub fn set_text(&mut self, text: String) {
        self.content = text;
    }

    pub fn get_text(&self) -> &str {
        &self.content
    }
}
