//! Define the general implementation of [LocalPlayer].
use super::{tetris_input_manager::TetrisInputManager, LocalPlayer, TetrisPlayer};
use crate::settings::BAG_TYPE;
use piston::Key;
use rand::SeedableRng;
use rand_pcg::Pcg32;
use ui_tetris::PistonKeybindings;

impl LocalPlayer {
    pub fn new(keybindings: PistonKeybindings) -> Self {
        let mut rng = Pcg32::seed_from_u64(0);
        let garbage_rng = Pcg32::seed_from_u64(0);

        let player_screen = TetrisPlayer::default(&mut rng, BAG_TYPE);

        LocalPlayer {
            player_screen,
            keyboard: TetrisInputManager::new(keybindings),
            freeze_frame: 0, // that's about 10 billion years at 60fps
            rng,
            garbage_rng,
        }
    }

    pub fn handle_key_press(&mut self, key: Key) {
        self.keyboard.set_pressed(key);
    }

    pub fn handle_key_release(&mut self, key: Key) {
        self.keyboard.set_released(key);
    }

    pub fn get_player(&self) -> &TetrisPlayer {
        &self.player_screen
    }

    pub fn get_keybindings(&self) -> PistonKeybindings {
        self.keyboard.get_keybindings()
    }

    pub fn set_new_keybindings(&mut self, keybindings: &PistonKeybindings) {
        self.keyboard.set_new_keybindings(keybindings);
    }

    pub fn reset(&mut self, seed: u64) {
        self.rng = Pcg32::seed_from_u64(seed);
        self.player_screen = TetrisPlayer::default(&mut self.rng, self.player_screen.bag_type());
        self.freeze_frame = 0;
    }

    pub fn push_garbage(&mut self, completed_lines: u32) {
        self.player_screen.push_garbage(completed_lines);
    }

    pub(in crate::tetris_game) fn score(&self) -> u32 {
        self.player_screen.score()
    }

    pub(in crate::tetris_game) fn player_data(&self) -> &TetrisPlayer {
        &self.player_screen
    }
}
