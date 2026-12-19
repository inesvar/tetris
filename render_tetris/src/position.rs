use graphics::math::Scalar;

#[derive(Clone, Copy, Default)]
pub struct Position {
    pub x: Scalar,
    pub y: Scalar,
}

impl Position {
    pub const fn new(x: Scalar, y: Scalar) -> Self {
        Self { x, y }
    }
}

impl From<[Scalar; 2]> for Position {
    fn from([x, y]: [Scalar; 2]) -> Self {
        Self::new(x, y)
    }
}
