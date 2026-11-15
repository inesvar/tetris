//! Define `struct` [TetrisInputManager].
//!
//! Known differences from the 2009 Tetris Guideline :
//! - [TetrisCommand::SoftDrop] also has auto-repeat, not just [TetrisCommand::Right] and [TetrisCommand::Left]
//! - when opposing auto-repeating keys are held down and one of them is released, the auto-repeat delay is only reapplied
//!   if the direction changes, contradicting 5.2 Auto-repeat (but not play.tetris.com)
use super::key_lookup::KeyLookup;
use core_tetris::{TetrisCommand, TetrisInputKey};
use piston::Key;
use std::collections::{HashMap, HashSet};
use ui_tetris::Keybindings;

pub(super) type PistonInputManager = TetrisInputManager<Key>;

/// Stores relevant keyboard inputs in order to output the right [TetrisCommand]s at each `update`.
pub(super) struct TetrisInputManager<K: TetrisInputKey> {
    now: u32,
    pressed_at: HashMap<TetrisCommand, u32>,
    pressed_down: HashSet<TetrisCommand>,
    // Some inputs have to be ignored. A typical example is when both right and left
    // keys are long pressed (cf Guideline 5.2 Auto-Repeat).
    pressed_down_and_ignored: HashSet<TetrisCommand>,
    key_lookup: KeyLookup<K>,
    configuration: TetrisInputConfiguration,
}

struct TetrisInputConfiguration {
    auto_repeat_delay: u32,
    auto_repeat_speed: u32,
}

impl TetrisInputConfiguration {
    fn should_auto_repeat_be_applied(&self, duration: u32) -> bool {
        duration
            .checked_sub(self.auto_repeat_delay)
            .is_some_and(|duration| duration % self.auto_repeat_speed == 0)
    }
}

const AUTO_REPEAT_CONFIGURATION: TetrisInputConfiguration = TetrisInputConfiguration {
    auto_repeat_delay: 20, // should be around 0.3s (36) according to the Guideline 5.2 Auto-repeat
    auto_repeat_speed: 3, // the tetrimino should move from one side of the Matrix to the other in about 0.5s (60) according to the Guideline 5.2 Auto-repeat
};

impl<K: TetrisInputKey> TetrisInputManager<K> {
    pub(super) fn new(keybindings: Keybindings<K>) -> Self {
        let key_lookup = KeyLookup::<K>::from(&keybindings);
        TetrisInputManager {
            now: 0,
            pressed_at: HashMap::new(),
            pressed_down: HashSet::new(),
            pressed_down_and_ignored: HashSet::new(),
            key_lookup,
            configuration: AUTO_REPEAT_CONFIGURATION,
        }
    }

    pub(super) fn commands_to_apply(&mut self) -> Vec<TetrisCommand> {
        let commands = TetrisCommand::ALL
            .iter()
            .copied()
            .filter(|command| self.should_apply_command(*command))
            .collect();

        // println!("commands_to_apply {:?}", commands);
        self.now = self.now.wrapping_add(1);

        commands
    }

    pub(super) fn set_pressed(&mut self, key: K) {
        if let Some(command) = self.key_lookup.get_command(&key) {
            self.pressed_at.insert(command, self.now);
            self.pressed_down.insert(command);

            self.ignore_opposite_command(command);
        }
    }

    pub(super) fn set_released(&mut self, key: K) {
        if let Some(command) = self.key_lookup.get_command(&key) {
            self.pressed_down.remove(&command);
            self.pressed_down_and_ignored.remove(&command);

            self.unignore_opposite_command(command);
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
        // println!("should_apply_command {:?} {:?}", command, self.pressed_at.get(&command));
        match self.pressed_at.get(&command) {
            None => false,
            Some(a) if *a == self.now => true,
            Some(pressed_at) => {
                self.is_auto_repeated(command)
                    && self
                        .configuration
                        .should_auto_repeat_be_applied(self.now.wrapping_sub(*pressed_at))
            }
        }
    }

    fn is_auto_repeated(&self, command: TetrisCommand) -> bool {
        command.has_auto_repeat() && self.pressed_down.contains(&command)
    }

    fn ignore_opposite_command(&mut self, command: TetrisCommand) {
        if let Some(opposite_command) = command.opposite_auto_repeat_command() {
            if self.pressed_down.remove(&opposite_command) {
                self.pressed_down_and_ignored.insert(opposite_command);
            }
        }
    }

    fn unignore_opposite_command(&mut self, command: TetrisCommand) {
        if let Some(opposite_command) = command.opposite_auto_repeat_command() {
            if self.pressed_down_and_ignored.remove(&opposite_command) {
                self.pressed_at.insert(opposite_command, self.now); // that's what happens in play.tetris.com
                self.pressed_down.insert(opposite_command);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    fn create_direct_keybindings() -> Keybindings<TetrisCommand> {
        let values: HashMap<_, _> = TetrisCommand::ALL
            .into_iter()
            .map(|command| (command, vec![command]))
            .collect();
        Keybindings::<TetrisCommand>::new(values)
    }

    fn create_test_configuration() -> TetrisInputConfiguration {
        TetrisInputConfiguration {
            auto_repeat_delay: 2,
            auto_repeat_speed: 1,
        }
    }

    // Has auto-repeat delay and auto-repeat speed of 1, meaning an auto-repeated key triggers continuously.
    fn test_tetris_input_manager() -> TetrisInputManager<TetrisCommand> {
        let key_lookup = KeyLookup::<TetrisCommand>::from(&create_direct_keybindings());
        TetrisInputManager {
            now: 0,
            pressed_at: HashMap::new(),
            pressed_down: HashSet::new(),
            pressed_down_and_ignored: HashSet::new(),
            key_lookup,
            configuration: create_test_configuration(),
        }
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    fn a_command_should_be_applied_only_if_the_associated_key_is_pressed(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    fn a_command_should_be_applied_even_if_the_key_was_released_immediately(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = test_tetris_input_manager();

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
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    #[case(TetrisCommand::SoftDrop)]
    fn an_auto_repeat_command_should_be_repeated_after_a_delay(
        #[case] selected_command: TetrisCommand,
    ) {
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right)]
    #[case(TetrisCommand::Left)]
    #[case(TetrisCommand::SoftDrop)]
    fn an_auto_repeat_command_should_be_repeated_until_it_is_released(
        #[case] selected_command: TetrisCommand,
        #[values(3, 5)] duration: u32,
    ) {
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(selected_command);

        assert_eq!(instance.commands_to_apply(), vec![selected_command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![selected_command]);

        for _ in 0..duration {
            assert_eq!(instance.commands_to_apply(), vec![selected_command]);
        }

        instance.set_released(selected_command);
        assert_eq!(instance.commands_to_apply(), vec![]);
    }

    #[rstest]
    #[case(TetrisCommand::Right, TetrisCommand::Left)]
    #[case(TetrisCommand::Left, TetrisCommand::Right)]
    fn an_auto_repeat_command_silences_its_opposite_command(
        #[case] command: TetrisCommand,
        #[case] opposite_command: TetrisCommand,
    ) {
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(command);
        assert_eq!(instance.commands_to_apply(), vec![command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![command]);

        instance.set_pressed(opposite_command);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right, TetrisCommand::Left)]
    #[case(TetrisCommand::Left, TetrisCommand::Right)]
    fn a_silenced_auto_repeat_command_is_restored_when_the_opposite_is_released(
        #[case] command: TetrisCommand,
        #[case] opposite_command: TetrisCommand,
    ) {
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(command);
        assert_eq!(instance.commands_to_apply(), vec![command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![command]);

        instance.set_pressed(opposite_command);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);

        instance.set_released(opposite_command);
        assert_eq!(instance.commands_to_apply(), vec![command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right, TetrisCommand::Left)]
    #[case(TetrisCommand::Left, TetrisCommand::Right)]
    fn releasing_a_silenced_auto_repeat_does_not_trigger_a_delay(
        #[case] command: TetrisCommand,
        #[case] opposite_command: TetrisCommand,
    ) {
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(command);
        assert_eq!(instance.commands_to_apply(), vec![command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![command]);

        instance.set_pressed(opposite_command);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);
        assert_eq!(instance.commands_to_apply(), vec![]);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);

        instance.set_released(command);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);
        assert_eq!(instance.commands_to_apply(), vec![opposite_command]);
    }

    #[rstest]
    #[case(TetrisCommand::Right, TetrisCommand::Left)]
    #[case(TetrisCommand::Left, TetrisCommand::Right)]
    fn a_command_should_be_applied_even_if_its_opposite_was_pressed_immediately(
        #[case] command: TetrisCommand,
        #[case] opposite_command: TetrisCommand,
    ) {
        let mut instance = test_tetris_input_manager();

        instance.set_pressed(command);
        instance.set_pressed(opposite_command);

        let commands_to_apply = instance.commands_to_apply();
        assert!(commands_to_apply.contains(&command));
        assert!(commands_to_apply.contains(&opposite_command));
    }
}
