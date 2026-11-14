//! Define `struct` [TetrisInputManager].
//!
//! Known differences from the 2009 Tetris Guideline :
//! - [TetrisCommand::SoftDrop] also has auto-repeat, not just [TetrisCommand::Right] and [TetrisCommand::Left]
//! - if a key is pressed and released in between two [TetrisInputManager::update] calls,
//!   the associated [TetrisCommand] won't be carried out
//! - if a key is pressed down and its opposite key is pressed down in between two [TetrisInputManager::update] calls,
//!   the first associated [TetrisCommand] won't be carried out
use core_tetris::{TetrisCommand, TetrisInputKey};
use piston::Key;
use std::collections::HashMap;
use ui_tetris::Keybindings;

pub(super) type PistonInputManager = TetrisInputManager<Key>;

/// Stores relevant keyboard inputs in order to output the right [TetrisCommand]s at each `update`.
pub(super) struct TetrisInputManager<K: TetrisInputKey> {
    now: u64,
    pressed_at: HashMap<TetrisCommand, u64>,
    released: Vec<TetrisCommand>,
    // Some inputs have to be ignored. A typical example is when both right and left
    // keys are long pressed (cf Guideline 5.2 Auto-Repeat).
    temporarily_ignored: HashMap<TetrisCommand, u64>,
    key_lookup: KeyLookup<K>,
}

#[derive(Debug)]
struct KeyLookup<K: TetrisInputKey>(HashMap<K, TetrisCommand>);

const AUTO_REPEAT_DELAY: u64 = 20; // should be around 0.3s (36) according to the Guideline 5.2 Auto-repeat
const AUTO_REPEAT_SPEED: u64 = 3; // the tetrimino should move from one side of the Matrix to the other in about 0.5s (60) according to the Guideline 5.2 Auto-repeat

impl<K: TetrisInputKey> TetrisInputManager<K> {
    pub(super) fn new(keybindings: Keybindings<K>) -> Self {
        let key_lookup = KeyLookup::<K>::from(&keybindings);
        TetrisInputManager {
            now: 0,
            pressed_at: HashMap::new(),
            released: Vec::new(),
            temporarily_ignored: HashMap::new(),
            key_lookup,
        }
    }

    pub(super) fn should_apply_command(&self, command: TetrisCommand) -> bool {
        match self.key_is_pressed_since(command) {
            None => false,
            Some(0) => true,
            Some(duration) => {
                command.has_auto_repeat()
                    && duration
                        .checked_sub(AUTO_REPEAT_DELAY)
                        .is_some_and(|duration| duration % AUTO_REPEAT_SPEED == 0)
            }
        }
    }

    pub(super) fn set_pressed(&mut self, key: K) {
        if let Some(command) = self.key_lookup.get_command(&key) {
            self.pressed_at.insert(command, self.now);

            self.ignore_opposite_command(command);
        }
    }

    pub(super) fn set_released(&mut self, key: K) {
        if let Some(command) = self.key_lookup.get_command(&key) {
            self.released.push(command);
        }
    }

    /// Increments the timer count.
    pub(super) fn update(&mut self) {
        let mut released = Vec::new();
        std::mem::swap(&mut released, &mut self.released);
        for command in released {
            self.pressed_at.remove(&command);
            self.temporarily_ignored.remove(&command);

            self.unignore_opposite_command(command);
        }

        self.now = self.now.wrapping_add(1);
    }

    fn key_is_pressed_since(&self, command: TetrisCommand) -> Option<u64> {
        self.pressed_at
            .get(&command)
            .map(|pressed_at| self.now.wrapping_sub(*pressed_at))
    }

    pub(super) fn get_keybindings(&self) -> Keybindings<K> {
        Keybindings::<K>::from(&self.key_lookup)
    }

    pub(super) fn set_new_keybindings(&mut self, keybindings: &Keybindings<K>) {
        self.key_lookup = KeyLookup::<K>::from(keybindings);
    }

    fn ignore_opposite_command(&mut self, command: TetrisCommand) {
        if let Some(opposite_command) = command.opposite_auto_repeat_command() {
            if let Some(opposite_started_at) = self.pressed_at.remove(&opposite_command) {
                self.temporarily_ignored
                    .insert(opposite_command, opposite_started_at);
            }
        }
    }

    fn unignore_opposite_command(&mut self, command: TetrisCommand) {
        if let Some(opposite_command) = command.opposite_auto_repeat_command() {
            if let Some(opposite_started_at) = self.temporarily_ignored.remove(&opposite_command) {
                self.pressed_at
                    .insert(opposite_command, opposite_started_at);
            }
        }
    }
}

impl<K: TetrisInputKey> From<&Keybindings<K>> for KeyLookup<K> {
    fn from(keybindings: &Keybindings<K>) -> Self {
        let mut lookup = HashMap::new();
        for (command, keys) in keybindings.iter() {
            for key in keys {
                lookup.insert(*key, *command);
            }
        }

        KeyLookup(lookup)
    }
}

impl<K: TetrisInputKey> From<&KeyLookup<K>> for Keybindings<K> {
    fn from(key_lookup: &KeyLookup<K>) -> Keybindings<K> {
        let mut keybindings: HashMap<TetrisCommand, Vec<K>> = HashMap::new();
        for (key, command) in key_lookup.iter() {
            keybindings.entry(*command).or_default().push(*key)
        }

        Keybindings::<K>::new(keybindings)
    }
}

impl<K: TetrisInputKey> KeyLookup<K> {
    pub fn get_command(&self, key: &K) -> Option<TetrisCommand> {
        self.0.get(key).copied()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &TetrisCommand)> {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(Keybindings::<TetrisCommand>::default())]
    #[case(create_test_keybindings())]
    fn no_command_should_be_applied_while_no_keys_are_pressed(
        #[case] keybindings: Keybindings<TetrisCommand>,
    ) {
        let mut instance = TetrisInputManager::new(keybindings);

        for _ in 0..=AUTO_REPEAT_DELAY + AUTO_REPEAT_SPEED {
            for command in TetrisCommand::ALL {
                assert!(!instance.should_apply_command(command));
            }
            instance.update();
        }
    }

    fn create_test_keybindings() -> Keybindings<TetrisCommand> {
        let values: HashMap<_, _> = TetrisCommand::ALL
            .into_iter()
            .map(|command| (command, vec![command]))
            .collect();
        Keybindings::<TetrisCommand>::new(values)
    }

    #[rstest]
    #[case(TetrisCommand::Clockwise)]
    #[case(TetrisCommand::Counterclockwise)]
    fn command_should_be_applied_only_if_the_associated_key_was_pressed(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_test_keybindings());

        instance.set_pressed(selected_command);

        for command in TetrisCommand::ALL {
            assert_eq!(
                instance.should_apply_command(command),
                command == selected_command
            );
        }
    }

    #[rstest]
    #[case(TetrisCommand::Clockwise)]
    #[case(TetrisCommand::Counterclockwise)]
    fn command_should_be_applied_even_if_released_happened_before_next_update(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_test_keybindings());

        instance.set_pressed(selected_command);
        instance.set_released(selected_command);

        assert!(instance.should_apply_command(selected_command));
    }

    #[rstest]
    #[case(TetrisCommand::Clockwise)]
    #[case(TetrisCommand::Counterclockwise)]
    #[case(TetrisCommand::HalfTurn)]
    #[case(TetrisCommand::HardDrop)]
    #[case(TetrisCommand::Hold)]
    fn command_without_auto_repeat_should_be_applied_only_once(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_test_keybindings());

        instance.set_pressed(selected_command);
        assert!(instance.should_apply_command(selected_command));

        for _ in 1..=AUTO_REPEAT_DELAY + AUTO_REPEAT_SPEED {
            instance.update();
            assert!(!instance.should_apply_command(selected_command));
        }
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    #[case(TetrisCommand::SoftDrop)]
    fn command_with_auto_repeat_should_be_applied_again_after_delay(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_test_keybindings());

        instance.set_pressed(selected_command);
        assert!(instance.should_apply_command(selected_command));

        for update in 1..=AUTO_REPEAT_DELAY {
            instance.update();
            assert_eq!(
                instance.should_apply_command(selected_command),
                update == AUTO_REPEAT_DELAY
            );
        }

        for update in 1..=AUTO_REPEAT_SPEED {
            instance.update();
            assert_eq!(
                instance.should_apply_command(selected_command),
                update == AUTO_REPEAT_SPEED
            );
        }
    }
}
