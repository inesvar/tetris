use super::{Position, TextStyle};

#[derive(Clone)]
pub struct Text {
    pub content: String,
    pub visual: TextStyle,
    pub center: Position,
}

impl Text {
    pub fn new(content: String, visual: TextStyle, center: Position) -> Self {
        Self {
            content,
            visual,
            center,
        }
    }
}
