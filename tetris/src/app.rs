use crate::tetris_game::TetrisGame;
use local_ip_address::local_ip;
use piston::MouseButton;
use piston::UpdateArgs;
use piston_window::Key;
use ui_tetris::interactive_widget_manager::{InteractiveWidgetManager, TextType};
use ui_tetris::HOST_PORT;
use ui_tetris::{PlayerConfig, ViewState};

pub struct App {
    pub game: TetrisGame,
    pub view_state: ViewState,
    pub cursor_position: [f64; 2],
    pub widget_manager: InteractiveWidgetManager,
    pub clock: f64,
}

impl App {
    pub fn new() -> Self {
        App {
            game: TetrisGame::new(),
            view_state: ViewState::MainMenu,
            cursor_position: [0.0, 0.0],
            widget_manager: InteractiveWidgetManager::new_main_menu(false),
            clock: 0.0,
        }
    }

    pub fn handle_text_input(&mut self, input: &str) {
        self.widget_manager.handle_text_input(input)
    }

    pub fn handle_key_press(&mut self, key: Key) {
        if self.view_state == ViewState::Game {
            if let Some(game_flow_change) = self.game.handle_key_press(key) {
                self.game.update_game_flow(game_flow_change);
            }
        }
        self.widget_manager.handle_key_press(key);
    }

    pub fn handle_remote(&mut self) {
        if let Some(view) = self.game.handle_remote() {
            self.set_view(view);
        }
    }

    pub fn handle_key_release(&mut self, key: Key) {
        if self.view_state == ViewState::Game {
            self.game.handle_key_release(key);
        }
    }

    pub fn is_remote(&self) -> bool {
        self.game.player_config.is_remote()
    }

    pub fn is_multiplayer(&self) -> bool {
        self.game.player_config.is_multiplayer()
    }

    pub fn handle_mouse_press(&mut self, button: MouseButton) {
        if button == MouseButton::Left {
            self.widget_manager.handle_left_click(&self.cursor_position);
        }
    }

    pub fn handle_mouse_release(&mut self, button: MouseButton) {
        if button == MouseButton::Left {
            self.widget_manager.handle_left_click_release();
        }
    }

    pub(crate) fn set_view(&mut self, view_state: ViewState) {
        println!(
            "setting view from {:?} to {:?}",
            self.view_state, view_state
        );
        if self.view_state == view_state {
            return;
        }
        let from_game = self.view_state == ViewState::Game;
        if from_game {
            self.game.pause();
        }
        if self.view_state == ViewState::Settings {
            for (id, player) in self.game.mut_local_players().iter_mut().enumerate() {
                player.set_new_keybindings(&self.widget_manager.get_new_keybindings(id));
            }
        }
        self.view_state = view_state;
        match self.view_state {
            ViewState::MainMenu => {
                self.widget_manager = InteractiveWidgetManager::new_main_menu(from_game);
            }
            ViewState::Settings => {
                self.widget_manager =
                    InteractiveWidgetManager::new_settings(self.game.keybindings(), from_game);
            }
            ViewState::Game => {
                self.widget_manager =
                    InteractiveWidgetManager::new_tetris_game(self.game.player_config.nb_players());
            }
            ViewState::CreateRoom => {
                /* let mut file = File::create("local_port.txt").unwrap();
                file.write(HOST_PORT.as_bytes()).unwrap(); */
                let local_ip = local_ip().unwrap().to_string() + HOST_PORT;
                //let local_ip = "127.0.0.1".to_string() + HOST_PORT;
                self.game.set_player_config(PlayerConfig::Viewer(local_ip));
                self.widget_manager = InteractiveWidgetManager::new_create_room();
            }
            ViewState::JoinRoom => {
                /* let mut file = File::create("local_port.txt").unwrap();
                file.write(GUEST_PORT.as_bytes()).unwrap(); */
                self.widget_manager = InteractiveWidgetManager::new_join_room();
            }
        }
    }

    pub fn update(&mut self, args: &UpdateArgs) {
        self.clock += args.dt;

        if self.view_state == ViewState::Game {
            self.game.update(args);
            self.widget_manager
                .set_text(TextType::Timer, self.game.get_timer_text());
        }

        self.widget_manager.update_clipboard();
        self.widget_manager.update_from_text();

        if self.widget_manager.pause_was_requested() && self.view_state == ViewState::Game {
            self.game.toggle_pause()
        }

        if let Some(view_change_button) = self.widget_manager.requested_view_change() {
            let view = view_change_button.requested_view_change();

            if let Some(player_config) = view_change_button.requested_player_config_change() {
                self.game.set_player_config(player_config);
            }
            self.set_view(view);
        };
    }
}
