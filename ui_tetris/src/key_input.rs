use crate::clickable::{Bounded, Clickable};
use crate::text_input::TextInput;
use crate::{DEFAULT_KEY_INPUT_HEIGHT, DEFAULT_KEY_INPUT_WIDTH};
use graphics::math::Scalar;
use piston::Key;
use render_tetris::Position;

pub struct KeyInput {
    pub(super) text_input: TextInput,
    pub(super) keys: Vec<Key>,
    pub(super) initial_keys: Vec<Key>,
}

impl KeyInput {
    pub(super) fn new_with_info(
        center_x: Scalar,
        center_y: Scalar,
        keys: &[Key],
        info_text: &str,
    ) -> Self {
        let placeholder = keys_to_string(keys);
        let text_input = TextInput::new_with_text_info(
            center_x,
            center_y,
            DEFAULT_KEY_INPUT_WIDTH,
            DEFAULT_KEY_INPUT_HEIGHT,
            &placeholder,
            info_text,
        );
        KeyInput {
            text_input,
            keys: Vec::new(),
            initial_keys: keys.to_vec(),
        }
    }
}

impl Clickable for KeyInput {
    fn handle_left_click(&mut self, cursor_position: Position) {
        self.text_input.handle_left_click(cursor_position);
    }

    fn handle_left_click_release(&mut self, _: Position) {}

    fn is_focused(&self) -> bool {
        self.text_input.is_focused()
    }
}

impl Bounded for KeyInput {
    fn contains(&self, pos: Position) -> bool {
        self.text_input.contains(pos)
    }
}

impl KeyInput {
    pub(super) fn handle_key_press(&mut self, key: Key) {
        if self.text_input.focused {
            match key {
                Key::Backspace => {
                    self.pop_key();
                }
                Key::Return => {
                    self.text_input.handle_key_press(key);
                }
                _ => {
                    self.push_key(key);
                }
            }
        }
    }

    fn push_key(&mut self, key: Key) {
        if key != Key::Unknown {
            self.text_input.text.push_str(&format!("{key:?}, "));
            self.keys.push(key);
        }
    }

    fn pop_key(&mut self) {
        self.keys.pop();
        self.text_input.text.set_text(keys_to_string(&self.keys));
    }
}

fn keys_to_string(keys: &[Key]) -> String {
    let mut s = String::new();
    for key in keys {
        s.push_str(&format!("{:?}, ", *key));
    }
    s
}
