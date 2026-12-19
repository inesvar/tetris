//! Implement [RenderTetrisUi] for [Piston2dOpenGlRenderer] (rendering [InteractiveWidgetManager] composed of [Text], [TextInput], [KeyInput], [Button]).
use super::button::Button;
use super::clickable::Clickable;
use super::interactive_widget_manager::{InteractiveWidgetManager, TextType};
use super::key_input::KeyInput;
use super::text_input::TextInput;
use super::{CURSOR_BLINK_PERIOD, WINDOW_HALF_WIDTH};
use core_tetris::render::RunningState;
use graphics::color::{GRAY, RED, SILVER};
use graphics::{Rectangle as RectangleStyle, Transformed};
use render_tetris::{rectangle, Text, TextStyle};
use render_tetris::{Piston2dOpenGlRenderer, Position, RenderBasicShapes};

/// Rendering an [InteractiveWidgetManager].
pub trait RenderTetrisUi: RenderBasicShapes {
    fn render_widget_manager(
        &mut self,
        manager: &InteractiveWidgetManager,
        running_state: &RunningState,
    );
    fn render_text(&mut self, text: &Text) {
        self.render_text_with_content(&text.visual, &text.content, &text.center);
    }
    fn render_text_input(&mut self, input: &TextInput);
    fn render_key_input(&mut self, key_input: &KeyInput) {
        self.render_text_input(&key_input.text_input);
    }
    fn render_button(&mut self, button: &Button);
}

impl RenderTetrisUi for Piston2dOpenGlRenderer<'_> {
    fn render_text_input(&mut self, input: &TextInput) {
        let old_transform = self.transform;
        let Position { x, y } = rectangle::get_center(input.rect);
        self.transform = self.transform.trans(x, y);

        let color = if input.is_focused() { RED } else { SILVER };
        let outline_rect = graphics::Rectangle::new_border(color, 1.0);
        outline_rect.draw(
            rectangle::get_relative_rect(input.rect),
            &self.draw_state,
            self.transform,
            &mut self.gl,
        );

        let display_cursor = self.elapsed_secs() % CURSOR_BLINK_PERIOD < CURSOR_BLINK_PERIOD / 2.0;

        self.render_text_with_content(
            &input.input_visual,
            input.text_content(display_cursor),
            &Position::default(),
        );

        self.render_text(&input.info_text);

        self.transform = old_transform;
    }

    fn render_button(&mut self, button: &Button) {
        let color = if button.is_focused() { GRAY } else { SILVER };
        self.render_rectangle(button.rect.get(), &RectangleStyle::new(color));

        self.render_text_with_content(
            &TextStyle::dark(),
            &button.text,
            &rectangle::get_center(button.rect.get()),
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
