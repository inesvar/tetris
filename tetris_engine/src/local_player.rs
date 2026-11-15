//! Define `struct` [LocalPlayer].
use super::{Keybindings, TetrisEngine, TetrisInputManager};
use core_tetris::{
    GameOverError, TetrisCommand, TetrisInputKey, TetrisPlayer, TetrisPlayerConfiguration,
};
use rand::SeedableRng;
use rand_pcg::Pcg32;

/// [LocalPlayer] is a wrapper around [TetrisPlayer].
/// [TetrisPlayer] handles deterministic logic, while [TetrisPlayer]
/// additionally handles time and I/O.
pub struct LocalPlayer<K: TetrisInputKey> {
    player_screen: TetrisPlayer,
    keyboard: TetrisInputManager<K>,
    freeze_frame: u64,
    /// Random generator for the next pieces of tetromino.
    rng: Pcg32,
    /// Random generator for garbage gaps.
    garbage_rng: Pcg32,
}

impl<K: TetrisInputKey> LocalPlayer<K> {
    pub fn new(keybindings: Keybindings<K>) -> Self {
        let mut rng = Pcg32::seed_from_u64(0);
        let garbage_rng = Pcg32::seed_from_u64(0);

        let player_screen = TetrisPlayer::default(&mut rng, TetrisPlayerConfiguration::default());

        LocalPlayer {
            player_screen,
            keyboard: TetrisInputManager::<K>::new(keybindings),
            freeze_frame: 0, // that's about 10 billion years at 60fps
            rng,
            garbage_rng,
        }
    }

    /// Returns either garbage lines to send out or [GameOverError].
    pub fn update(&mut self, tetris_engine: &TetrisEngine) -> Result<u32, GameOverError> {
        let mut garbage_to_send = 0;
        for command in self.keyboard.commands_to_apply() {
            garbage_to_send += self.player_screen.apply_player_move(
                command,
                &mut self.rng,
                &mut self.garbage_rng,
            )?;
            if command == TetrisCommand::HardDrop {
                self.freeze_frame = tetris_engine.frame_counter.wrapping_sub(1);
            }
        }

        if tetris_engine
            .frame_counter
            .is_multiple_of(tetris_engine.fall_speed_divide)
            && !self.player_screen.apply_gravity()
            && self.freeze_frame < tetris_engine.frame_counter
        {
            // if the tetromino just reached the bottom, update the freeze_frame
            self.freeze_frame = tetris_engine.frame_counter + tetris_engine.freeze;
        }

        // Freeze the tetromino if it reached the bottom previously and can't go down anymore
        if tetris_engine.frame_counter == self.freeze_frame && !self.player_screen.apply_gravity() {
            garbage_to_send += self.player_screen.apply_player_move(
                TetrisCommand::HardDrop,
                &mut self.rng,
                &mut self.garbage_rng,
            )?;
        }

        Ok(garbage_to_send)
    }

    pub fn handle_key_press(&mut self, key: K) {
        self.keyboard.set_pressed(key);
    }

    pub fn handle_key_release(&mut self, key: K) {
        self.keyboard.set_released(key);
    }

    pub fn set_new_keybindings(&mut self, keybindings: &Keybindings<K>) {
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
}

impl<K: TetrisInputKey> LocalPlayer<K> {
    pub fn get_player(&self) -> &TetrisPlayer {
        &self.player_screen
    }

    pub fn get_keybindings(&self) -> Keybindings<K> {
        self.keyboard.get_keybindings()
    }

    pub fn score(&self) -> u32 {
        self.player_screen.score()
    }

    pub fn player_data(&self) -> &TetrisPlayer {
        &self.player_screen
    }
}
