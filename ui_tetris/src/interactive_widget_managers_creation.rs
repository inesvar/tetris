use super::interactive_widget_manager::{
    ButtonType, CurrentViewButton, InteractiveWidgetManager, TextInputType, TextType,
    ViewChangeButton,
};
use super::{button::Button, key_input::KeyInput, text_input::TextInput};
use super::{
    DEFAULT_BUTTON_HEIGHT, DEFAULT_BUTTON_WIDTH, DEFAULT_BUTTON_Y_SPACING, DEFAULT_SCORE_TEXT_Y,
    DEFAULT_WINDOW_HEIGHT, DEFAULT_WINDOW_WIDTH, TOP_LINE_HEIGHT, WINDOW_HALF_WIDTH,
};
use core_tetris::TetrisCommand;
use graphics::math::Scalar;
use piston::Key;
use render_tetris::{Position, Text, TextStyle};
use render_tetris::{BLOCK_SIZE, DEFAULT_GRID_X};
use tetris_engine::Keybindings;

impl InteractiveWidgetManager {
    pub fn new_main_menu(from_game: bool) -> InteractiveWidgetManager {
        let mut manager = Self::new_tetris_view();

        manager.add_central_column_buttons(
            [
                ViewChangeButton::ToSinglePlayerGame,
                ViewChangeButton::ToCreateRoom,
                ViewChangeButton::ToJoinRoom,
                ViewChangeButton::ToSettings,
                ViewChangeButton::ToTwoLocalGame,
            ],
            1,
        );

        if from_game {
            manager.add_button_custom_size(
                ViewChangeButton::BackToGame,
                Position::new((5.0 * DEFAULT_WINDOW_WIDTH) / 65.0, TOP_LINE_HEIGHT),
                Position::new(DEFAULT_BUTTON_WIDTH / 6.0, DEFAULT_BUTTON_HEIGHT / 2.0),
            );
        }

        manager
    }

    pub fn new_settings(
        settings: impl Iterator<Item = Keybindings<Key>>,
        from_game: bool,
    ) -> InteractiveWidgetManager {
        let mut manager = Self::new_tetris_view();

        let mut horizontal_offset = 0.0;

        for (i, setting) in settings.enumerate() {
            manager.add_two_column_key_inputs(
                [
                    TetrisCommand::SoftDrop,
                    TetrisCommand::Clockwise,
                    TetrisCommand::HardDrop,
                    TetrisCommand::Counterclockwise,
                    TetrisCommand::Right,
                    TetrisCommand::HalfTurn,
                    TetrisCommand::Left,
                    TetrisCommand::Hold,
                ],
                i,
                horizontal_offset,
                &setting,
            );

            horizontal_offset += DEFAULT_WINDOW_WIDTH;
        }

        if !from_game {
            manager.add_back_to_menu_button();
        } else {
            manager.add_button_custom_size(
                ViewChangeButton::BackToGame,
                Position::new(
                    horizontal_offset - (5.0 * DEFAULT_WINDOW_WIDTH) / 65.0,
                    TOP_LINE_HEIGHT,
                ),
                Position::new(DEFAULT_BUTTON_WIDTH / 6.0, DEFAULT_BUTTON_HEIGHT / 2.0),
            );
        }

        manager
    }

    pub fn new_tetris_game(nb_players: usize) -> InteractiveWidgetManager {
        let mut manager = InteractiveWidgetManager::new_tetris_view();

        manager.add_tetris_game_texts();

        manager.add_back_to_menu_button();

        manager.add_button_custom_size(
            CurrentViewButton::ToPause,
            Position::new((13.0 * DEFAULT_WINDOW_WIDTH) / 65.0, TOP_LINE_HEIGHT),
            Position::new(DEFAULT_BUTTON_WIDTH / 5.0, DEFAULT_BUTTON_HEIGHT / 2.0),
        );

        let window_width = DEFAULT_WINDOW_WIDTH * nb_players as f64;

        manager.add_button_custom_size(
            ViewChangeButton::ToSettings,
            Position::new(
                window_width - 7.0 / 65.0 * DEFAULT_WINDOW_WIDTH,
                TOP_LINE_HEIGHT,
            ),
            Position::new(DEFAULT_BUTTON_WIDTH / 3.5, DEFAULT_BUTTON_HEIGHT / 2.0),
        );

        manager
    }

    pub fn new_create_room() -> InteractiveWidgetManager {
        let mut manager = Self::new_tetris_view();

        manager.add_back_to_menu_button();
        manager.add_central_column_buttons([CurrentViewButton::CopyToClipboard], 0);

        manager
    }

    pub fn new_join_room() -> InteractiveWidgetManager {
        let mut manager = InteractiveWidgetManager::new_tetris_view();

        let room_ip_input = TextInput::new(
            Position::new(WINDOW_HALF_WIDTH, DEFAULT_WINDOW_HEIGHT / 3.0),
            "Join room",
        );

        manager
            .text_inputs
            .insert(TextInputType::IpAddressInput, room_ip_input);

        manager.add_back_to_menu_button();
        manager.add_central_column_buttons([ViewChangeButton::ToTwoRemoteGame], 0);
        manager.add_central_column_buttons([CurrentViewButton::PasteFromClipboard], -1);

        manager
    }

    fn new_tetris_view() -> Self {
        let mut manager = Self::default();
        manager
            .texts
            .insert(TextType::Title, Text::new_tetris_app_title());
        manager
    }

    fn add_back_to_menu_button(&mut self) {
        self.add_button_custom_size(
            ViewChangeButton::BackToMainMenu,
            Position::new((5.0 * DEFAULT_WINDOW_WIDTH) / 65.0, TOP_LINE_HEIGHT),
            Position::new(DEFAULT_BUTTON_WIDTH / 6.0, DEFAULT_BUTTON_HEIGHT / 2.0),
        );
    }

    fn add_central_column_buttons(
        &mut self,
        buttons: impl IntoIterator<Item = impl Into<ButtonType>>,
        nb_buttons_above_middle: i32,
    ) {
        for (pos, button_type) in buttons.into_iter().enumerate() {
            self.add_button(
                button_type,
                Position::new(
                    WINDOW_HALF_WIDTH,
                    DEFAULT_WINDOW_HEIGHT / 2.0
                        + DEFAULT_BUTTON_Y_SPACING * (pos as f64 - nb_buttons_above_middle as f64),
                ),
            );
        }
    }

    fn add_two_column_key_inputs(
        &mut self,
        key_inputs: impl IntoIterator<Item = TetrisCommand>,
        player_id: usize,
        horizontal_offset: Scalar,
        keybindings: &Keybindings<Key>,
    ) {
        for (index, command) in key_inputs.into_iter().enumerate() {
            let (x, y) = grid_cell_center(index, 2);
            self.add_key_input(
                command,
                player_id,
                Position::new(x + horizontal_offset, y),
                keybindings,
            );
        }
    }

    fn add_key_input(
        &mut self,
        command: TetrisCommand,
        player: usize,
        center: Position,
        keybindings: &Keybindings<Key>,
    ) {
        let key_input = KeyInput::new_with_info(
            center,
            keybindings.get_keys(command),
            &format!("{command} Keys :"),
        );
        self.key_inputs.insert((command, player), key_input);
    }

    fn add_button(&mut self, button_type: impl Into<ButtonType>, center: Position) {
        let button_type = button_type.into();
        let button = Button::new(center, &button_type.to_string());
        self.buttons.insert(button_type, button);
    }

    fn add_tetris_game_texts(&mut self) {
        let restart_text = Text::new_title("Press R to (re)start");
        let timer_text = Text::new(
            String::new(),
            TextStyle::light(),
            Position::new(
                DEFAULT_GRID_X - 4.0 * BLOCK_SIZE,
                DEFAULT_SCORE_TEXT_Y + 1.5 * BLOCK_SIZE,
            ),
        );
        let pause_text = Text::new_title("Press P to resume");

        self.texts.insert(TextType::Restart, restart_text);
        self.texts.insert(TextType::Timer, timer_text);
        self.texts.insert(TextType::Pause, pause_text);
    }

    fn add_button_custom_size(
        &mut self,
        button_type: impl Into<ButtonType>,
        center: Position,
        size: Position,
    ) {
        let button_type = button_type.into();
        let button = Button::new_custom_size(center, size, &button_type.to_string());
        self.buttons.insert(button_type, button);
    }
}

fn grid_cell_center(index: usize, nb_columns: usize) -> (Scalar, Scalar) {
    let nb_columns = nb_columns.max(1);
    let column = index % nb_columns;
    let row = index / nb_columns;
    (
        DEFAULT_WINDOW_WIDTH / (2.0 * nb_columns as Scalar)
            + column as Scalar * (DEFAULT_WINDOW_WIDTH / nb_columns as Scalar),
        DEFAULT_WINDOW_HEIGHT / 2.0 + row as Scalar * DEFAULT_BUTTON_Y_SPACING,
    )
}
