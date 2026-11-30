use graphics::types::{Color, FontSize, Scalar};

#[derive(Clone)]
pub struct TextVisual {
    pub center_x: Scalar,
    pub center_y: Scalar,
    pub use_tetris_font: bool,
    pub view: graphics::Text,
}

impl TextVisual {
    pub(super) fn inner_new(
        use_tetris_font: bool,
        font_size: FontSize,
        center_x: Scalar,
        center_y: Scalar,
        color: Color,
    ) -> TextVisual {
        TextVisual {
            center_x,
            center_y,
            use_tetris_font,
            view: graphics::text::Text::new_color(color, font_size),
        }
    }

    pub fn new(font_size: FontSize, x: Scalar, y: Scalar, color: Color) -> TextVisual {
        TextVisual::inner_new(false, font_size, x, y, color)
    }

    pub fn with_tetris_font(font_size: FontSize, x: Scalar, y: Scalar, color: Color) -> TextVisual {
        TextVisual::inner_new(true, font_size, x, y, color)
    }
}
