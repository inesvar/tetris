use super::Position;
use graphics::rectangle;
use graphics::types;
use graphics::types::Scalar;

#[derive(Clone, Copy)]
pub struct Rectangle {
    pub center: Position,
    pub(super) width: Scalar,
    pub(super) height: Scalar,
}

impl Rectangle {
    pub fn new(center_x: Scalar, center_y: Scalar, width: Scalar, height: Scalar) -> Self {
        Rectangle {
            center: Position::new(center_x, center_y),
            width,
            height,
        }
    }

    pub fn contains(&self, &[x, y]: &[Scalar; 2]) -> bool {
        x >= self.center.x - self.width / 2.0
            && x <= self.center.x + self.width / 2.0
            && y >= self.center.y - self.height / 2.0
            && y <= self.center.y + self.height / 2.0
    }

    pub fn get_dimensions(&self) -> types::Rectangle {
        rectangle::centered([0.0, 0.0, self.width / 2.0, self.height / 2.0])
    }

    pub fn get_absolute_dimensions(&self) -> types::Rectangle {
        rectangle::centered([
            self.center.x,
            self.center.y,
            self.width / 2.0,
            self.height / 2.0,
        ])
    }

    pub fn get_center(&self) -> (Scalar, Scalar) {
        (self.center.x, self.center.y)
    }
}
