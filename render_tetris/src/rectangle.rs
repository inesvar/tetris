use crate::Position;
use graphics::types::Rectangle;

pub fn get_center([x, y, w, h]: Rectangle) -> Position {
    Position::new(x + w / 2.0, y + h / 2.0)
}

pub fn get_relative_rect([_, _, w, h]: Rectangle) -> Rectangle {
    [-w / 2.0, -h / 2.0, w, h]
}

pub fn contains([x, y, w, h]: Rectangle, pos: Position) -> bool {
    x <= pos.x && pos.x <= x + w && pos.y >= y && pos.y <= y + h
}
