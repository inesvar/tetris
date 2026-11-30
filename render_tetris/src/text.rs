use super::TextProperties;

#[derive(Clone)]
pub struct Text {
    pub content: String,
    pub visual: TextProperties,
}

impl Text {
    pub fn new(content: String, visual: TextProperties) -> Self {
        Self { content, visual }
    }
}
