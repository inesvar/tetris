use super::StringEndingWithCursor;
use super::{DEFAULT_BUTTON_HEIGHT, DEFAULT_BUTTON_WIDTH, DEFAULT_BUTTON_Y_SPACING};
use crate::clickable::{Bounded, Clickable};
use graphics::color;
use graphics::ellipse::centered;
use graphics::math::Scalar;
use graphics::types::{Color, Rectangle};
use piston::Key;
use render_tetris::{rectangle, Position, Text, TextStyle};

pub struct TextInput {
    pub(super) rect: Rectangle,
    pub(super) text: StringEndingWithCursor,
    pub(super) input_visual: TextStyle,
    pub(super) info_text: Text,
    pub(super) placeholder: String, // TODO: should it be owned ?
    pub(super) focused: bool,
}

impl TextInput {
    pub(super) fn new(center_x: Scalar, center_y: Scalar, placeholder: &str) -> Self {
        TextInput::new_with_text_info(
            center_x,
            center_y,
            DEFAULT_BUTTON_WIDTH,
            DEFAULT_BUTTON_HEIGHT,
            placeholder,
            "",
        )
    }

    pub(super) fn new_with_text_info(
        center_x: Scalar,
        center_y: Scalar,
        width: Scalar,
        height: Scalar,
        placeholder: &str,
        info_text: &str,
    ) -> Self {
        Self {
            rect: centered([center_x, center_y, width / 2.0, height / 2.0]),
            info_text: Text::new(
                info_text.to_string(),
                TextStyle::light(),
                Position::new(0.0, -DEFAULT_BUTTON_Y_SPACING / 2.0),
            ),
            text: StringEndingWithCursor::default(),
            input_visual: TextStyle::light(),
            placeholder: String::from(placeholder),
            focused: false,
        }
    }
}

impl Clickable for TextInput {
    fn handle_left_click(&mut self, cursor_position: &[Scalar; 2]) {
        self.focused = self.contains(cursor_position.into());
    }

    fn handle_left_click_release(&mut self) {}
}

impl Bounded for TextInput {
    fn contains(&self, pos: Position) -> bool {
        rectangle::contains(self.rect, pos)
    }
}

impl TextInput {
    pub(super) fn handle_key_press(&mut self, key: Key) {
        if self.focused {
            match key {
                Key::Backspace => {
                    self.text.pop();
                }
                Key::Return => {
                    self.focused = false;
                }
                _ => {}
            }
        }
    }

    pub(super) fn handle_text_input(&mut self, text: &str) {
        if self.focused {
            self.text.push_str(text);
        }
    }

    pub(super) fn border_color(&self) -> Color {
        if self.focused {
            color::RED
        } else {
            color::SILVER
        }
    }

    pub(super) fn text_content(&self, display_cursor: bool) -> &str {
        if !self.focused && self.text.is_empty() {
            &self.placeholder
        } else {
            let cursor = self.focused && display_cursor;
            self.text.get_editable_text(cursor)
        }
    }
}
