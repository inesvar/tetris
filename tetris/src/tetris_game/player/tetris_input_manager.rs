//! Define `struct` [TetrisInputManager].
//!
//! Known differences from the 2009 Tetris Guideline :
//! - [TetrisCommand::SoftDrop] also has auto-repeat, not just [TetrisCommand::Right] and [TetrisCommand::Left]
//! - when opposing auto-repeating keys are held down and one of them is released, the auto-repeat delay is only reapplied
//!   if the direction changes, contradicting 5.2 Auto-repeat (but not play.tetris.com)
use core_tetris::{TetrisCommand, TetrisInputKey};
use piston::Key;
use std::collections::{HashMap, HashSet};
use ui_tetris::Keybindings;

pub(super) type PistonInputManager = TetrisInputManager<Key>;

/// Stores relevant keyboard inputs in order to output the right [TetrisCommand]s at each `update`.
pub(super) struct TetrisInputManager<K: TetrisInputKey> {
    now: u64,
    pressed_at: HashMap<TetrisCommand, u64>,
    // Some inputs have to be ignored. A typical example is when both right and left
    // keys are long pressed (cf Guideline 5.2 Auto-Repeat).
    pressed_at_with_auto_repeat_disabled: HashMap<TetrisCommand, u64>,
    released: HashSet<TetrisCommand>,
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
            pressed_at_with_auto_repeat_disabled: HashMap::new(),
            released: HashSet::new(),
            key_lookup,
        }
    }

    pub(super) fn commands_to_apply(&mut self) -> Vec<TetrisCommand> {
        let commands = TetrisCommand::ALL
            .iter()
            .copied()
            .filter(|command| self.should_apply_command(*command))
            .collect();

        self.update();

        commands
    }

    pub(super) fn set_pressed(&mut self, key: K) {
        if let Some(command) = self.key_lookup.get_command(&key) {
            self.pressed_at.insert(command, self.now);
            self.released.take(&command);

            self.ignore_opposite_command(command);
        }
    }

    pub(super) fn set_released(&mut self, key: K) {
        if let Some(command) = self.key_lookup.get_command(&key) {
            self.released.insert(command);
        }
    }

    pub(super) fn get_keybindings(&self) -> Keybindings<K> {
        Keybindings::<K>::from(&self.key_lookup)
    }

    pub(super) fn set_new_keybindings(&mut self, keybindings: &Keybindings<K>) {
        self.key_lookup = KeyLookup::<K>::from(keybindings);
    }
}

impl<K: TetrisInputKey> TetrisInputManager<K> {
    fn should_apply_command(&self, command: TetrisCommand) -> bool {
        match self.key_is_pressed_since(command) {
            None => false,
            Some(0) => true,
            Some(duration) => {
                self.has_auto_repeat(command)
                    && duration
                        .checked_sub(AUTO_REPEAT_DELAY)
                        .is_some_and(|duration| duration % AUTO_REPEAT_SPEED == 0)
            }
        }
    }

    fn update(&mut self) {
        let mut released = HashSet::new();
        std::mem::swap(&mut released, &mut self.released);
        for command in released {
            self.pressed_at.remove(&command);
            self.pressed_at_with_auto_repeat_disabled.remove(&command);

            self.unignore_opposite_command(command);
        }

        self.now = self.now.wrapping_add(1);
    }

    fn key_is_pressed_since(&self, command: TetrisCommand) -> Option<u64> {
        let pressed = self
            .pressed_at
            .get(&command)
            .or(self.pressed_at_with_auto_repeat_disabled.get(&command))?;

        Some(self.now.wrapping_sub(*pressed))
    }

    fn has_auto_repeat(&self, command: TetrisCommand) -> bool {
        command.has_auto_repeat() && self.pressed_at.contains_key(&command)
    }

    fn ignore_opposite_command(&mut self, command: TetrisCommand) {
        if let Some(opposite_command) = command.opposite_auto_repeat_command() {
            if let Some(opposite_started_at) = self.pressed_at.remove(&opposite_command) {
                self.pressed_at_with_auto_repeat_disabled
                    .insert(opposite_command, opposite_started_at);
            }
        }
    }

    fn unignore_opposite_command(&mut self, command: TetrisCommand) {
        if let Some(opposite_command) = command.opposite_auto_repeat_command() {
            if self
                .pressed_at_with_auto_repeat_disabled
                .remove(&opposite_command)
                .is_some()
            {
                self.pressed_at.insert(opposite_command, self.now);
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
    #[case(TetrisCommand::Clockwise)]
    #[case(TetrisCommand::Counterclockwise)]
    fn a_command_should_be_applied_only_if_the_associated_key_is_pressed(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Clockwise)]
    #[case(TetrisCommand::Counterclockwise)]
    fn a_command_should_be_applied_even_if_the_key_was_released_immediately(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(selected_command);
        instance.set_released(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Clockwise)]
    #[case(TetrisCommand::Counterclockwise)]
    #[case(TetrisCommand::HalfTurn)]
    #[case(TetrisCommand::HardDrop)]
    #[case(TetrisCommand::Hold)]
    fn a_regular_command_should_be_applied_only_once(#[case] selected_command: TetrisCommand) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(selected_command);
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);

        for _ in 1..=AUTO_REPEAT_DELAY + AUTO_REPEAT_SPEED {
            assert!(instance.commands_to_apply().is_empty());
        }
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    #[case(TetrisCommand::SoftDrop)]
    fn an_auto_repeat_command_should_be_repeated(#[case] selected_command: TetrisCommand) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(selected_command);
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);

        for _ in 1..AUTO_REPEAT_DELAY {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);

        for _ in 1..AUTO_REPEAT_SPEED {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    fn an_auto_repeat_command_should_be_repeated_even_if_last_release_happened_late(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_released(selected_command);
        instance.set_pressed(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);

        for _ in 1..AUTO_REPEAT_DELAY {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);

        for _ in 1..AUTO_REPEAT_SPEED {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    fn a_released_auto_repeat_command_should_not_be_repeated(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(selected_command);
        instance.set_released(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);

        for _ in 1..=AUTO_REPEAT_DELAY + AUTO_REPEAT_SPEED {
            assert!(instance.commands_to_apply().is_empty());
        }
    }

    #[rstest]
    #[case(TetrisCommand::Right, TetrisCommand::Left)]
    #[case(TetrisCommand::Left, TetrisCommand::Right)]
    fn an_auto_repeat_command_silences_its_opposite_command(
        #[case] command: TetrisCommand,
        #[case] opposite_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(command);
        instance.commands_to_apply();
        instance.set_pressed(opposite_command);
        instance.commands_to_apply();

        for _ in 1..AUTO_REPEAT_DELAY {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);

        for _ in 1..AUTO_REPEAT_SPEED {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right, TetrisCommand::Left)]
    #[case(TetrisCommand::Left, TetrisCommand::Right)]
    fn a_silenced_auto_repeat_command_is_restored_when_the_opposite_is_released(
        #[case] command: TetrisCommand,
        #[case] opposite_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(command);
        instance.commands_to_apply();
        instance.set_pressed(opposite_command);
        instance.commands_to_apply();

        for _ in 1..AUTO_REPEAT_DELAY {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);

        instance.set_released(opposite_command);
        instance.commands_to_apply();

        for _ in 1..AUTO_REPEAT_DELAY {
            assert!(instance.commands_to_apply().is_empty());
        }
        assert_eq!(instance.commands_to_apply(), vec![command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right, TetrisCommand::Left)]
    #[case(TetrisCommand::Left, TetrisCommand::Right)]
    fn a_command_should_be_applied_even_if_its_opposite_was_pressed_immediately(
        #[case] command: TetrisCommand,
        #[case] opposite_command: TetrisCommand,
    ) {
        let mut instance = TetrisInputManager::new(create_direct_keybindings());

        instance.set_pressed(command);
        instance.set_pressed(opposite_command);

        let commands_to_apply = instance.commands_to_apply();
        assert!(commands_to_apply.contains(&command));
        assert!(commands_to_apply.contains(&opposite_command));
    }

    fn create_direct_keybindings() -> Keybindings<TetrisCommand> {
        let values: HashMap<_, _> = TetrisCommand::ALL
            .into_iter()
            .map(|command| (command, vec![command]))
            .collect();
        Keybindings::<TetrisCommand>::new(values)
    }
}
