use super::{Piston2dOpenGlRenderer, Position, TextStyle};
use graphics::{types::Rectangle, CharacterCache, Rectangle as RectangleStyle};

pub trait RenderBasicShapes {
    fn render_text_with_content(
        &mut self,
        text_style: &TextStyle,
        content: &str,
        center: &Position,
    );
    fn render_rectangle<R: Into<Rectangle>>(&mut self, rect: R, style: &RectangleStyle);
}

impl RenderBasicShapes for Piston2dOpenGlRenderer<'_> {
    fn render_rectangle<R: Into<Rectangle>>(&mut self, rect: R, style: &RectangleStyle) {
        style.draw(rect, &self.draw_state, self.transform, &mut self.gl);
    }

    fn render_text_with_content(&mut self, text: &TextStyle, content: &str, center: &Position) {
        let font = if text.use_tetris_font {
            &mut self.assets.tetris_font
        } else {
            &mut self.assets.main_font
        };

        let top = font.character(text.view.font_size, 'A').unwrap().top();
        let text_width = font.width(text.view.font_size, content).unwrap();
        let top_left = [center.x - text_width / 2.0, center.y + top / 2.0];

        text.view
            .draw_pos(
                content,
                top_left,
                font,
                &self.draw_state,
                self.transform,
                &mut self.gl,
            )
            .unwrap();
    }
}
