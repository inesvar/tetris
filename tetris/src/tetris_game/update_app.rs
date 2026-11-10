//! Define the update function of [App].
//!
//! [update()](App::update()) is called before each render when the game is active.
use super::{remote::OutboundMessage, PlayerConfig, RunningState};
use crate::app::{App, ViewState};
use crate::tetris_game::TetrisGame;
use piston::UpdateArgs;
use ui_tetris::interactive_widget_manager::{TextType, ViewChangeButton};

impl TetrisGame {
    fn update_running_game(&mut self) {
        self.frame_counter = self.frame_counter.wrapping_add(1);
        // update the falling speed and freeze speed
        match self.clock {
            i if i <= 30.0 => {
                self.fall_speed_divide = 50;
                self.freeze = 50
            }
            i if i <= 60.0 => {
                self.fall_speed_divide = 40;
                self.freeze = 50
            }
            i if i <= 90.0 => {
                self.fall_speed_divide = 30;
                self.freeze = 50
            }
            i if i <= 120.0 => {
                self.fall_speed_divide = 20;
                self.freeze = 50
            }
            _ => {
                self.fall_speed_divide = 15;
                self.freeze = 50
            }
        }

        if let PlayerConfig::TwoRemote {
            local_ip: _,
            remote_ip: _,
        } = self.player_config
        {
            // add garbage
            for player in &mut self.local_players {
                let completed_lines = self.remote_player[0].get_garbage_to_send();
                if completed_lines != 0 {
                    println!("the adversary completed {} lines", completed_lines);
                }
                player.push_garbage(completed_lines);
            }
        }
        // update
        let mut garbage_to_send = Vec::new();
        for local_player in &mut self.local_players {
            let res = local_player.update(self.frame_counter, self.fall_speed_divide, self.freeze);
            let Ok(garbage) = res else {
                self.game_over();
                return;
            };
            garbage_to_send.push(garbage);
        }

        if let PlayerConfig::TwoLocal = self.player_config {
            // add garbage
            self.local_players[1].push_garbage(garbage_to_send[0]);
            self.local_players[0].push_garbage(garbage_to_send[1]);
        } else if let PlayerConfig::TwoRemote {
            local_ip: _,
            remote_ip: _,
        } = self.player_config
        {
            self.send_message(OutboundMessage::TetrisPlayer((
                self.local_players[0].player_data(),
                garbage_to_send[0],
            )));
        }
    }

    fn update(&mut self, args: &UpdateArgs) {
        if matches!(
            self.running,
            RunningState::NotRunning | RunningState::Paused
        ) {
            return;
        }

        self.clock += args.dt;

        if self.running == RunningState::Starting {
            if self.clock > 3.0 {
                self.start();
            }
            for player in &self.local_players {
                self.send_message(OutboundMessage::TetrisPlayer((player.player_data(), 0)));
            }
        } else if self.running == RunningState::Running {
            self.update_running_game();
        }
    }
}

impl App {
    /// update is called before each render so that the informations on the screen are as recent as possible.
    ///
    /// It's responsible for the following :
    /// - update the data in the view, for instance :
    ///     - in [ViewState::Settings], update the settings
    ///     - if the game is running, update the grid and check that the game still runs
    /// - change the view if necessary
    pub fn update(&mut self, args: &UpdateArgs) {
        self.clock += args.dt;

        if self.view_state == ViewState::CreateRoom {
            self.widget_manager.update_clipboard();
        } else if self.view_state == ViewState::JoinRoom {
            self.widget_manager.update_clipboard();
            self.widget_manager.update_from_text();
        }
        if matches!(self.view_state, ViewState::Game(_)) {
            self.game.update(args);
            self.widget_manager
                .set_text(TextType::Timer, self.game.get_timer_text());
        }

        // then eventually change the view
        let Some(result) = self.widget_manager.update_view() else {
            return;
        };
        match result {
            ViewChangeButton::ToPause => {
                if matches!(self.view_state, ViewState::Game(_)) {
                    self.game.toggle_pause()
                }
            }
            ViewChangeButton::BackToMainMenu => {
                println!("back to main menu");
                self.game.pause();
                self.set_view(ViewState::MainMenu)
            }
            ViewChangeButton::ToSettings => {
                self.game.pause();
                self.set_view(ViewState::Settings)
            }
            ViewChangeButton::ToSinglePlayerGame => {
                if self.game.player_config != PlayerConfig::Local {
                    self.game.set_player_config(PlayerConfig::Local);
                }
                self.set_view(ViewState::Game(1))
            }
            ViewChangeButton::ToCreateRoom => self.set_view(ViewState::CreateRoom),
            ViewChangeButton::ToJoinRoom => {
                if self.game.player_config == PlayerConfig::Local {
                    self.set_view(ViewState::JoinRoom)
                } else if self.game.player_config.is_remote() {
                    self.set_view(ViewState::Game(2))
                }
            }
            ViewChangeButton::ToTwoRemoteGameInfo {
                local_ip,
                remote_ip,
            } => {
                self.game.set_player_config(PlayerConfig::TwoRemote {
                    local_ip: local_ip.clone(),
                    remote_ip,
                });
                self.set_view(ViewState::Game(2));
                self.game.send_message(OutboundMessage::Hello(local_ip));
                self.game.send_message(OutboundMessage::TetrisPlayer((
                    self.game.local_players[0].player_data(),
                    0,
                )));
            }
            ViewChangeButton::ToTwoLocalGame => {
                if self.game.player_config != PlayerConfig::TwoLocal {
                    self.game.set_player_config(PlayerConfig::TwoLocal);
                }
                self.set_view(ViewState::Game(2))
            }
            ViewChangeButton::BackToGame => match &self.game.player_config {
                PlayerConfig::TwoLocal => self.set_view(ViewState::Game(2)),
                PlayerConfig::Local => self.set_view(ViewState::Game(1)),
                PlayerConfig::TwoRemote {
                    local_ip: _,
                    remote_ip: _,
                } => self.set_view(ViewState::Game(2)),
                _ => unreachable!(),
            },
        }
    }
}
