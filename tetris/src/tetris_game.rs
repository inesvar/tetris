//! Application that handles the menu, game logic and configuration.
mod network_manager;
mod piston_keybindings_ext;
mod remote;
mod render_app;
mod update;

use crate::settings::*;
use crate::tetris_game::remote::InboundMessage;
use crate::utils::formattings::format_seconds;
use crate::{game_flow_change::GameFlowChange, once};
use core_tetris::render::RunningState;
use local_ip_address::local_ip;
use network_manager::NetworkManager;
use piston_keybindings_ext::PistonKeybindingsExt;
use piston_window::Key;
use rand::RngExt;
pub(super) use remote::OutboundMessage;
use remote::RemotePlayer;
pub use render_app::RenderTetrisApp;
use tetris_engine::{Keybindings, LocalPlayer, TetrisEngine};
use ui_tetris::{PlayerConfig, ViewState, HOST_PORT};

pub struct TetrisGame {
    local_players: Vec<LocalPlayer<Key>>, // TODO: what about storing the first two in the third ?
    remote_player: Vec<RemotePlayer>,     // TODO: what about storing the first two in the third ?
    pub player_config: PlayerConfig,      // TODO: what about storing the first two in the third ?
    running: RunningState,
    pub clock: f64,
    settings_manager: Settings,
    tetris_engine: TetrisEngine,
    network_manager: NetworkManager,
}

impl TetrisGame {
    pub(super) fn new() -> Self {
        let mut rng = rand::rng();
        let seed: u64 = rng.random();
        let player_config = PlayerConfig::Local;

        let local_player: LocalPlayer<Key> = LocalPlayer::new(Keybindings::<Key>::new_local());
        let players: Vec<LocalPlayer<Key>> = vec![local_player];
        let rem_players: Vec<RemotePlayer> = vec![];

        let settings_manager = Settings::new(seed);

        let tetris_engine = TetrisEngine::default();

        let network_manager = NetworkManager::default();

        TetrisGame {
            local_players: players,
            remote_player: rem_players,
            player_config,
            running: RunningState::NotRunning,
            settings_manager,
            clock: 0.0,
            tetris_engine,
            network_manager,
        }
    }

    pub(super) fn mut_local_players(&mut self) -> &mut Vec<LocalPlayer<Key>> {
        &mut self.local_players
    }

    pub(super) fn keybindings(&self) -> impl Iterator<Item = Keybindings<Key>> + use<'_> {
        self.local_players
            .iter()
            .map(|player| player.get_keybindings())
    }

    // NOT idempotent
    pub fn set_player_config(&mut self, player_config: PlayerConfig) {
        // make the game unactive
        self.running = RunningState::NotRunning;
        self.network_manager.kill_previous_listener();

        println!("SETTING PLAYER CONFIG {:?}", player_config);
        let local_player: LocalPlayer<Key>;
        let remote_player: RemotePlayer;

        match &player_config {
            PlayerConfig::Local => {
                local_player = LocalPlayer::new(Keybindings::<Key>::new_local());
                self.local_players = vec![local_player];
                self.remote_player = vec![];
            }
            PlayerConfig::Viewer => {
                self.local_players = vec![];
                if self.remote_player.is_empty() {
                    remote_player = RemotePlayer::new();
                    self.remote_player = vec![remote_player];
                    let local_ip = local_ip().unwrap().to_string() + HOST_PORT;
                    self.remote_player[0].listen(&local_ip);
                }
            }
            PlayerConfig::TwoRemote {
                local_ip,
                remote_ip,
            } => {
                local_player = LocalPlayer::new(Keybindings::<Key>::new_local());
                self.local_players = vec![local_player];
                println!("Opened TCP stream");
                if self.remote_player.is_empty() {
                    remote_player = RemotePlayer::new();
                    self.remote_player = vec![remote_player];
                    self.remote_player[0].listen(local_ip);
                }
                self.network_manager = NetworkManager::new(local_ip, remote_ip.to_string());
                if !self.network_manager.is_host() {
                    self.network_manager
                        .send_message(OutboundMessage::Hello(local_ip.to_string()));
                    self.network_manager
                        .send_message(OutboundMessage::TetrisPlayer((
                            self.local_players[0].player_data(),
                            0,
                        )));
                }
            }
            PlayerConfig::TwoLocal => {
                local_player = LocalPlayer::new(Keybindings::<Key>::new_two_local(0));
                let second_local = LocalPlayer::new(Keybindings::<Key>::new_two_local(1));
                self.local_players = vec![local_player, second_local];
                self.remote_player = vec![];
            }
        }

        self.player_config = player_config;
    }

    pub(super) fn handle_key_press(&mut self, key: Key) -> Option<GameFlowChange> {
        if self.running == RunningState::NotRunning && RESTART_KEYS.contains(&key) {
            Some(GameFlowChange::Restart)
        } else if self.running == RunningState::Paused && PAUSE_KEYS.contains(&key) {
            Some(GameFlowChange::Resume)
        } else if self.running == RunningState::Running && PAUSE_KEYS.contains(&key) {
            Some(GameFlowChange::Pause)
        } else {
            if self.running == RunningState::Running {
                for player in self.local_players.iter_mut() {
                    player.handle_key_press(key)
                }
            }
            None
        }
    }

    pub fn handle_key_release(&mut self, key: Key) {
        for player in &mut self.local_players {
            player.handle_key_release(key);
        }
    }

    pub(super) fn update_game_flow(&mut self, game_flow_change: GameFlowChange) {
        match game_flow_change {
            GameFlowChange::Restart => {
                if self.running == RunningState::NotRunning {
                    self.restart()
                }
            }
            GameFlowChange::Resume => self.resume(),
            GameFlowChange::Pause => self.pause(),
            GameFlowChange::GameOver => {
                if self.running == RunningState::Running {
                    self.game_over()
                }
            }
        }
    }

    pub(super) fn handle_remote(&mut self) -> Option<ViewState> {
        once!("handle remote was called");
        let remote_player = self.remote_player.first()?;
        let game_flow_change = remote_player.get_last_message()?;

        match game_flow_change {
            InboundMessage::GameFlowChange(game_flow_change) => {
                self.update_game_flow(game_flow_change);
                if matches!(
                    game_flow_change,
                    GameFlowChange::Restart | GameFlowChange::Resume
                ) {
                    Some(ViewState::Game)
                } else {
                    None
                }
            }
            InboundMessage::Settings(new_settings) => {
                self.settings_manager = new_settings;
                for player in &mut self.local_players {
                    player.reset(self.settings_manager.seed);
                }
                self.network_manager.set_is_synchronized();
                if self.network_manager.is_host() {
                    self.restart()
                } else {
                    self.network_manager
                        .send_message(OutboundMessage::Settings(&self.settings_manager));
                }
                None
            }
            InboundMessage::Hello(remote_ip) => {
                let local_ip = local_ip().unwrap().to_string() + HOST_PORT;
                //let local_ip = "127.0.0.1".to_string() + HOST_PORT;
                let player_config = PlayerConfig::TwoRemote {
                    local_ip,
                    remote_ip,
                };
                self.set_player_config(player_config);
                self.network_manager
                    .send_message(OutboundMessage::TetrisPlayer((
                        self.local_players[0].player_data(),
                        0,
                    )));
                Some(ViewState::Game)
            }
            _ => None,
        }
    }

    pub(super) fn toggle_pause(&mut self) {
        if self.running == RunningState::Paused {
            self.resume();
        } else if self.running == RunningState::Running {
            self.pause();
        }
    }

    pub(super) fn pause(&mut self) {
        if self.running == RunningState::Running {
            println!("PAUSE");
            self.network_manager
                .send_message(OutboundMessage::GameFlowChange(GameFlowChange::Pause));
            self.running = RunningState::Paused;
        }
    }

    fn resume(&mut self) {
        if self.running == RunningState::Paused {
            println!("RESUME");
            self.network_manager
                .send_message(OutboundMessage::GameFlowChange(GameFlowChange::Resume));
            self.running = RunningState::Running;
        }
    }

    /// Starts a countdown then starts the game. Inn TwoRemote mode, sends a synchronizing message.
    pub(super) fn restart(&mut self) {
        match &self.player_config {
            PlayerConfig::TwoRemote {
                local_ip: _,
                remote_ip: _,
            } => {
                if self.network_manager.is_synchronized() {
                    println!("RESTART");
                    self.network_manager
                        .send_message(OutboundMessage::GameFlowChange(GameFlowChange::Restart));
                } else if self.network_manager.is_host() {
                    println!("HOST SYNCHRONIZE");
                    let mut rng = rand::rng();
                    self.settings_manager.seed = rng.random();
                    self.network_manager
                        .send_message(OutboundMessage::Settings(&self.settings_manager));
                    return;
                } else {
                    self.network_manager
                        .send_message(OutboundMessage::GameFlowChange(GameFlowChange::Restart));
                    return;
                }
            }
            PlayerConfig::TwoLocal | PlayerConfig::Local => {
                let mut rng = rand::rng();
                self.settings_manager.seed = rng.random();
                for player in &mut self.local_players {
                    player.reset(self.settings_manager.seed);
                }
            }
            _ => {}
        }
        self.clock = 0.0;
        self.running = RunningState::Starting;
    }

    /// Makes the game active.
    fn start(&mut self) {
        self.clock = 0.0;
        self.running = RunningState::Running;
    }

    /// Makes the game unactive.
    fn game_over(&mut self) {
        println!("GAMEOVER");
        self.running = RunningState::NotRunning;
        self.network_manager.set_game_over();
    }

    pub(super) fn get_timer_text(&self) -> String {
        match self.running {
            RunningState::Running | RunningState::Paused => format_seconds(self.clock),
            _ => format_seconds(0.0),
        }
    }
}
