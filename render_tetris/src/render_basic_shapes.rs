use super::{Piston2dOpenGlRenderer, Position, Rectangle, TextStyle};
use graphics::{rectangle, types::Color, CharacterCache, Transformed};

pub trait RenderBasicShapes {
    fn render_text_with_content(
        &mut self,
        text_style: &TextStyle,
        content: &str,
        center: &Position,
    );
    fn render_rectangle(&mut self, rect: &Rectangle, color: Color);
}

impl RenderBasicShapes for Piston2dOpenGlRenderer<'_> {
    fn render_rectangle(&mut self, rect: &Rectangle, color: Color) {
        rectangle(
            color,
            rect.get_absolute_dimensions(),
            self.transform,
            &mut self.gl,
        );
    }

    fn render_text_with_content(&mut self, text: &TextStyle, content: &str, center: &Position) {
        let old_transform = self.transform;

        let font = if text.use_tetris_font {
            &mut self.assets.tetris_font
        } else {
            &mut self.assets.main_font
        };

        let char = font.character(text.view.font_size, 'A').unwrap();
        let top = char.top();

        let text_width = font.width(text.view.font_size, content).unwrap();
        self.transform = self
            .transform
            .trans(center.x - text_width / 2.0, center.y + top / 2.0);

        text.view
            .draw(
                content,
                font,
                &self.draw_state,
                self.transform,
                &mut self.gl,
            )
            .unwrap();

        self.transform = old_transform;
    }
}
