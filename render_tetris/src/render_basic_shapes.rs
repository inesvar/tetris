use super::{Color, Piston2dOpenGlRenderer, Position, Rectangle, TextStyle};
use graphics::{ellipse::centered, CharacterCache, Rectangle as RectangleStyle};

pub trait RenderBasicShapes {
    fn render_text_with_content(
        &mut self,
        text_style: &TextStyle,
        content: &str,
        center: &Position,
    );
    fn render_rectangle(&mut self, rect: Rectangle, color: Color);
    fn render_rectangle_border(&mut self, rect: Rectangle, color: Color, thickness: f64);
}

impl RenderBasicShapes for Piston2dOpenGlRenderer<'_> {
    fn render_rectangle(&mut self, rect: Rectangle, color: Color) {
        let style = RectangleStyle::new(color);
        style.draw(
            self.to_renderer_rectangle(rect),
            &self.draw_state,
            self.transform,
            &mut self.gl,
        );
    }

    fn render_rectangle_border(&mut self, rect: Rectangle, color: Color, thickness: f64) {
        let style = RectangleStyle::new_border(color, thickness);
        style.draw(
            self.to_renderer_rectangle(rect),
            &self.draw_state,
            self.transform,
            &mut self.gl,
        );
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

impl Piston2dOpenGlRenderer<'_> {
    fn to_renderer_rectangle(&self, rect: Rectangle) -> graphics::types::Rectangle {
        centered([
            rect.center.x,
            rect.center.y,
            rect.size.x / 2.0,
            rect.size.y / 2.0,
        ])
    }
}
