use graphics::types::{Color, FontSize, Scalar};

// TODO: EditableText should use Text and be separated
#[derive(Clone)]
pub struct Text {
    pub center_x: Scalar,
    pub center_y: Scalar,
    content: String,
    pub use_tetris_font: bool,
    pub view: graphics::Text,
}

impl Text {
    pub fn inner_new(
        text: &str,
        use_tetris_font: bool,
        font_size: FontSize,
        center_x: Scalar,
        center_y: Scalar,
        color: Color,
    ) -> Text {
        let mut content = String::from(text);
        content.push('|');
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

    pub fn set_text(&mut self, text: String) {
        self.content = text;
        self.content.push('|');
    }

    pub fn push_str(&mut self, end: &str) {
        self.content.pop();
        self.content.push_str(end);
        self.content.push('|');
    }

    pub fn pop(&mut self) {
        self.content.pop();
        self.content.pop();
        self.content.push('|');
    }

    pub fn is_empty(&self) -> bool {
        self.content.eq("|")
    }

    pub fn get_editable_text(&self, display_cursor: bool) -> &str {
        &self.content[0..self
            .content
            .len()
            .saturating_sub(usize::from(!display_cursor))]
    }

    pub fn get_text(&self) -> &str {
        &self.content[0..self.content.len().saturating_sub(1)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("hello", "hello|")]
    #[case("", "|")]
    fn get_editable_text_is_correct(#[case] input: &str, #[case] expected: &str) {
        let text = Text::new(input, 10, 0.0, 0.0, Color::default());

        assert_eq!(text.get_editable_text(false), input);
        assert_eq!(text.get_editable_text(true), expected);
    }
}
