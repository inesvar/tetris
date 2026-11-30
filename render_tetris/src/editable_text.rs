use super::Text;
use graphics::types::{Color, FontSize, Scalar};

pub struct EditableText(Text);

impl EditableText {
    fn inner_new(
        text: &str,
        use_tetris_font: bool,
        font_size: FontSize,
        center_x: Scalar,
        center_y: Scalar,
        color: Color,
    ) -> EditableText {
        let mut instance = Self(Text::inner_new(
            "",
            use_tetris_font,
            font_size,
            center_x,
            center_y,
            color,
        ));
        instance.push_str(text);
        instance
    }

    pub fn with_tetris_font(
        text: &str,
        font_size: FontSize,
        x: Scalar,
        y: Scalar,
        color: Color,
    ) -> EditableText {
        Self::inner_new(text, true, font_size, x, y, color)
    }

    pub fn new(
        text: &str,
        font_size: FontSize,
        x: Scalar,
        y: Scalar,
        color: Color,
    ) -> EditableText {
        Self::inner_new(text, false, font_size, x, y, color)
    }

    pub fn set_text(&mut self, text: String) {
        self.0.content = text;
        self.0.content.push('|');
    }

    pub fn push_str(&mut self, end: &str) {
        self.0.content.pop();
        self.0.content.push_str(end);
        self.0.content.push('|');
    }

    pub fn pop(&mut self) {
        self.0.content.pop();
        self.0.content.pop();
        self.0.content.push('|');
    }

    pub fn is_empty(&self) -> bool {
        self.0.content.eq("|")
    }

    pub fn get_editable_text(&self, display_cursor: bool) -> &str {
        &self.0.content[0..self
            .0
            .content
            .len()
            .saturating_sub(usize::from(!display_cursor))]
    }

    /// Careful, this method returns the underlying [Text] with the appended cursor.
    pub fn get_text(&self) -> &Text {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("hello", "hello|")]
    #[case("", "|")]
    fn editable_text_is_terminated_by_a_cursor(#[case] input: &str, #[case] expected: &str) {
        let text = EditableText::new(input, 10, 0.0, 0.0, Color::default());

        assert_eq!(text.get_editable_text(false), input);
        assert_eq!(text.get_editable_text(true), expected);
    }

    #[rstest]
    #[case("hello", "hello", "hellohello|")]
    #[case("he", "llo", "hello|")]
    fn editable_text_is_terminated_by_a_cursor_after_push_str(
        #[case] input: &str,
        #[case] append: &str,
        #[case] expected: &str,
    ) {
        let mut text = EditableText::new(input, 10, 0.0, 0.0, Color::default());

        text.push_str(append);

        assert_eq!(text.get_editable_text(true), expected);
        assert!(expected.starts_with(text.get_editable_text(false)));
        assert_eq!(expected.len(), text.get_editable_text(false).len() + 1);
    }

    #[rstest]
    #[case("hello", "hello", "hello|")]
    #[case("he", "llo", "llo|")]
    fn editable_text_is_terminated_by_a_cursor_after_set_text(
        #[case] input: &str,
        #[case] append: &str,
        #[case] expected: &str,
    ) {
        let mut text = EditableText::new(input, 10, 0.0, 0.0, Color::default());

        text.set_text(append.to_string());

        assert_eq!(text.get_editable_text(true), expected);
        assert!(expected.starts_with(text.get_editable_text(false)));
        assert_eq!(expected.len(), text.get_editable_text(false).len() + 1);
    }

    #[rstest]
    #[case("hello", "hell|")]
    #[case("he", "h|")]
    fn editable_text_is_terminated_by_a_cursor_after_pop(
        #[case] input: &str,
        #[case] expected: &str,
    ) {
        let mut text = EditableText::new(input, 10, 0.0, 0.0, Color::default());

        text.pop();

        assert_eq!(text.get_editable_text(true), expected);
        assert!(expected.starts_with(text.get_editable_text(false)));
        assert_eq!(expected.len(), text.get_editable_text(false).len() + 1);
    }

    #[rstest]
    #[case("hello")]
    #[case("he")]
    fn calling_pop_repeatedly_empties_the_content(#[case] input: &str) {
        let mut text = EditableText::new(input, 10, 0.0, 0.0, Color::default());

        for _ in 0..input.len() + 1 {
            text.pop();
        }

        assert!(text.is_empty());
    }
}
