use super::clickable::{Bounded, Clickable};
use super::{DEFAULT_BUTTON_HEIGHT, DEFAULT_BUTTON_WIDTH};
use graphics::types::Scalar;
use render_tetris::{Position, Rectangle};
use std::cell::Cell;

#[derive(Clone)]
pub struct Button {
    pub(super) rect: Cell<Rectangle>,
    pub(super) text: String,
    has_been_pressed: bool, // TODO: probably overkill at 60fps, and won't be used at faster rates
    is_pressed: bool,
}

impl Button {
    pub(super) fn new(center_x: Scalar, center_y: Scalar, text: &str) -> Self {
        Self::new_custom_size(
            center_x,
            center_y,
            DEFAULT_BUTTON_WIDTH,
            DEFAULT_BUTTON_HEIGHT,
            text,
        )
    }

    pub(super) fn new_custom_size(
        center_x: Scalar,
        center_y: Scalar,
        width: Scalar,
        height: Scalar,
        text: &str,
    ) -> Self {
        Self {
            rect: Cell::new(Rectangle::new(
                Position::new(center_x, center_y),
                Position::new(width, height),
            )),
            text: text.to_string(),
            has_been_pressed: false,
            is_pressed: false,
        }
    }
}

impl Clickable for Button {
    fn handle_left_click(&mut self, cursor_position: Position) {
        if self.contains(cursor_position) {
            self.is_pressed = true;
        };
    }

    fn handle_left_click_release(&mut self, cursor_position: Position) {
        if self.contains(cursor_position) && self.is_pressed {
            self.has_been_pressed = true;
        };
        self.is_pressed = false;
    }

    fn is_focused(&self) -> bool {
        self.is_pressed
    }
}

impl Bounded for Button {
    fn contains(&self, pos: Position) -> bool {
        self.rect.get().contains(pos)
    }
}

impl Button {
    // TODO: see if it's really useful
    pub(super) fn peek_has_been_pressed(&self) -> bool {
        self.has_been_pressed
    }

    pub(super) fn has_been_pressed(&mut self) -> bool {
        let has_been_pressed = self.has_been_pressed;
        self.has_been_pressed = false;
        has_been_pressed
    }
}
