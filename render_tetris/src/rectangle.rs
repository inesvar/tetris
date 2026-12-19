use super::Position;

#[derive(Clone, Copy)]
pub struct Rectangle {
    pub(super) center: Position,
    pub(super) size: Position,
}

impl Rectangle {
    pub fn new(center: Position, size: Position) -> Self {
        Self { center, size }
    }

    pub fn get_center(&self) -> Position {
        self.center
    }

    pub fn get_relative_rect(&self) -> Rectangle {
        Rectangle::new(Position::default(), self.size)
    }

    pub fn contains(&self, pos: Position) -> bool {
        (pos.x - self.center.x).abs() <= self.size.x && (pos.y - self.center.y).abs() <= self.size.y
    }
}
