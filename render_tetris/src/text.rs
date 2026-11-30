use super::TextVisual;

#[derive(Clone)]
pub struct Text {
    pub content: String,
    pub visual: TextVisual,
}

impl Text {
    pub fn new(content: String, visual: TextVisual) -> Self {
        Self { content, visual }
    }
}
