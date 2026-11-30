pub struct StringEndingWithCursor(String);

impl StringEndingWithCursor {
    pub fn set_text(&mut self, text: String) {
        self.0 = text;
        self.0.push('|');
    }

    pub fn push_str(&mut self, end: &str) {
        self.0.pop();
        self.0.push_str(end);
        self.0.push('|');
    }

    pub fn pop(&mut self) {
        self.0.pop();
        self.0.pop();
        self.0.push('|');
    }

    pub fn is_empty(&self) -> bool {
        self.0.eq("|")
    }

    pub fn get_editable_text(&self, display_cursor: bool) -> &str {
        &self.0[0..self.0.len().saturating_sub(usize::from(!display_cursor))]
    }
}

impl Default for StringEndingWithCursor {
    fn default() -> Self {
        Self(String::from("|"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn new_terminated_string_is_empty() {
        let instance = StringEndingWithCursor::default();

        assert!(instance.is_empty());
    }

    #[rstest]
    fn string_stays_terminated_after_push_str(#[values("hello", "goodbye")] content: &str) {
        let mut instance = StringEndingWithCursor::default();

        instance.push_str(content);

        assert_eq!(instance.get_editable_text(false), content);
        assert_eq!(instance.get_editable_text(true), format!("{content}|"));
    }

    #[rstest]
    fn string_stays_terminated_after_set_text(#[values("hello", "goodbye")] content: &str) {
        let mut instance = StringEndingWithCursor::default();

        instance.set_text(content.to_string());

        assert_eq!(instance.get_editable_text(false), content);
        assert_eq!(instance.get_editable_text(true), format!("{content}|"));
    }

    #[rstest]
    #[case("hello", "hell|")]
    #[case("he", "h|")]
    fn editable_text_is_terminated_by_a_cursor_after_pop(
        #[case] input: &str,
        #[case] expected: &str,
    ) {
        let mut text = StringEndingWithCursor::default();

        text.set_text(input.to_string());
        text.pop();

        assert_eq!(text.get_editable_text(true), expected);

        assert!(expected.starts_with(text.get_editable_text(false)));
        assert_eq!(expected.len(), text.get_editable_text(false).len() + 1);
    }

    #[rstest]
    #[case("hello")]
    #[case("he")]
    fn calling_pop_repeatedly_empties_the_content(#[case] input: &str) {
        let mut text = StringEndingWithCursor::default();

        for _ in 0..input.len() + 1 {
            text.pop();
        }

        assert!(text.is_empty());
    }
}
