use super::clickable::{Bounded, Clickable};
use super::{DEFAULT_BUTTON_HEIGHT, DEFAULT_BUTTON_WIDTH};
use graphics::color::{GRAY, SILVER};
use graphics::ellipse::centered;
use graphics::types::{Color, Rectangle, Scalar};
use render_tetris::{rectangle, Position, Text, TextStyle};
use std::cell::Cell;

/// Button that changes color when pressed.
/// The widget manager will know the button was pressed when it makes its next query.
#[derive(Clone)]
pub struct Button {
    pub(super) rect: Cell<Rectangle>,
    pub(super) text: Text,
    color: Color,
    color_when_pressed: Color,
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
            rect: Cell::new(centered([center_x, center_y, width / 2.0, height / 2.0])),
            text: Text::new(text.to_string(), TextStyle::dark(), Position::default()),
            color: SILVER,
            color_when_pressed: GRAY,
            has_been_pressed: false,
            is_pressed: false,
        }
    }
}

impl Clickable for Button {
    fn handle_left_click(&mut self, cursor_position: &[Scalar; 2]) {
        if self.contains(cursor_position.into()) {
            println!("button press");
            self.is_pressed = true;
            self.has_been_pressed = true;
        };
    }

    fn handle_left_click_release(&mut self) {
        self.is_pressed = false;
    }
}

impl Bounded for Button {
    fn contains(&self, pos: Position) -> bool {
        rectangle::contains(self.rect.get(), pos)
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

    pub(super) fn color(&self) -> Color {
        if self.is_pressed {
            self.color_when_pressed
        } else {
            self.color
        }
    }
}
