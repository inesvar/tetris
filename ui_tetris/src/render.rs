//! Implement [RenderTetrisUi] for [Piston2dOpenGlRenderer] (rendering [InteractiveWidgetManager] composed of [Text], [TextInput], [KeyInput], [Button]).
use super::button::Button;
use super::interactive_widget_manager::{InteractiveWidgetManager, TextType};
use super::key_input::KeyInput;
use super::text_input::TextInput;
use super::{CURSOR_BLINK_PERIOD, WINDOW_HALF_WIDTH};
use core_tetris::render::RunningState;
use graphics::types::Color;
use graphics::{color, rectangle, CharacterCache, Transformed};
use render_tetris::{Piston2dOpenGlRenderer, Position, Rectangle};
use render_tetris::{Text, TextStyle};

/// Rendering an [InteractiveWidgetManager].
pub trait RenderTetrisUi {
    fn render_widget_manager(
        &mut self,
        manager: &InteractiveWidgetManager,
        running_state: &RunningState,
    );
    /// Uses `content` instead of the [Text::content] field in `text_style`.
    fn render_text_with_content(
        &mut self,
        text_style: &TextStyle,
        content: &str,
        center: &Position,
    );
    fn render_text(&mut self, text: &Text) {
        self.render_text_with_content(&text.visual, &text.content, &text.center);
    }
    fn render_text_input(&mut self, input: &TextInput);
    fn render_key_input(&mut self, key_input: &KeyInput) {
        self.render_text_input(&key_input.text_input);
    }
    fn render_button(&mut self, button: &Button);
    fn render_rectangle(&mut self, rect: &Rectangle, color: Color);
}

impl RenderTetrisUi for Piston2dOpenGlRenderer<'_> {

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

    fn render_text_input(&mut self, input: &TextInput) {
        let old_transform = self.transform;
        let (center_x, center_y) = input.rect.get_center();
        self.transform = self.transform.trans(center_x, center_y);

        let color = if input.focused {
            color::RED
        } else {
            color::SILVER
        };

        let outline_rect = graphics::Rectangle::new_border(color, 1.0);
        outline_rect.draw(
            input.rect.get_dimensions(),
            &self.draw_state,
            self.transform,
            &mut self.gl,
        );

        if !input.focused && input.text.is_empty() {
            self.render_text_with_content(
                &input.input_visual,
                &input.placeholder,
                &Position::default(),
            );
        } else {
            let cursor = input.focused
                && self.elapsed_secs() % CURSOR_BLINK_PERIOD < CURSOR_BLINK_PERIOD / 2.0;
            self.render_text_with_content(
                &input.input_visual,
                input.text.get_editable_text(cursor),
                &Position::default(),
            );
        }

        self.render_text(&input.info_text);

        self.transform = old_transform;
    }

    fn render_button(&mut self, button: &Button) {
        self.render_rectangle(&button.rect.get(), button.color());

        self.render_text_with_content(
            &button.text.visual,
            &button.text.content,
            &button.rect.get().center,
        );
    }

    fn render_widget_manager(
        &mut self,
        manager: &InteractiveWidgetManager,
        running_state: &RunningState,
    ) {
        let old_transform = self.transform;
        self.transform = self.transform.trans(WINDOW_HALF_WIDTH, 0.0);
        match running_state {
            RunningState::NotRunning => {
                if let Some(restart) = manager.texts.get(&TextType::Restart) {
                    self.render_text(restart);
                } else if let Some(title) = manager.texts.get(&TextType::Title) {
                    self.render_text(title);
                }
            }
            RunningState::Running | RunningState::Starting => {
                if let Some(title) = manager.texts.get(&TextType::Title) {
                    self.render_text(title);
                }
            }
            RunningState::Paused => {
                if let Some(pause) = manager.texts.get(&TextType::Pause) {
                    self.render_text(pause);
                } else if let Some(title) = manager.texts.get(&TextType::Title) {
                    self.render_text(title);
                }
            }
        }
        self.transform = old_transform;

        if let Some(timer) = manager.texts.get(&TextType::Timer) {
            self.render_text(timer);
        }

        for button in manager.buttons.values() {
            self.render_button(button);
        }

        for text_input in manager.text_inputs.values() {
            self.render_text_input(text_input);
        }
        for key_input in manager.key_inputs.values() {
            self.render_key_input(key_input);
        }
    }
}
