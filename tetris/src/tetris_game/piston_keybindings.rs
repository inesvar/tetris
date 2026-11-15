use core_tetris::TetrisCommand;
use piston::Key;
use tetris_engine::Keybindings;

const FALL_KEYS_1P: [Key; 2] = [Key::Down, Key::NumPad2];
const HARD_DROP_KEYS_1P: [Key; 2] = [Key::Space, Key::NumPad8];
const RIGHT_KEYS_1P: [Key; 2] = [Key::Right, Key::NumPad6];
const LEFT_KEYS_1P: [Key; 2] = [Key::Left, Key::NumPad4];
const CLOCKWISE_KEYS_1P: [Key; 2] = [Key::Up, Key::NumPad5];
const COUNTERCLOCKWISE_KEYS_1P: [Key; 2] = [Key::NumPad0, Key::NumPad7];
const HALF_TURN_1P: [Key; 1] = [Key::A];
const HOLD_KEYS_1P: [Key; 2] = [Key::C, Key::NumPadEnter];

// First value is for the player on the left, second value for the player on the right
const FALL_KEYS_2P: [Key; 2] = [Key::X, Key::NumPad2];
const HARD_DROP_KEYS_2P: [Key; 2] = [Key::Z, Key::NumPad8];
const RIGHT_KEYS_2P: [Key; 2] = [Key::D, Key::NumPad6];
const LEFT_KEYS_2P: [Key; 2] = [Key::A, Key::NumPad4];
const CLOCKWISE_KEYS_2P: [Key; 2] = [Key::S, Key::NumPad5];
const COUNTERCLOCKWISE_KEYS_2P: [Key; 2] = [Key::Q, Key::NumPad7];
const HALF_TURN_2P: [Key; 2] = [Key::CapsLock, Key::NumPadPlus];
const HOLD_KEYS_2P: [Key; 2] = [Key::Space, Key::NumPadEnter];

pub type PistonKeybindings = Keybindings<Key>;

pub(super) trait PistonKeybindingsExt {
    fn new_local() -> Self;
    fn new_two_local(id: usize) -> Self;
}

impl PistonKeybindingsExt for PistonKeybindings {
    fn new_local() -> Self {
        let keys = [
            (TetrisCommand::SoftDrop, Vec::from(FALL_KEYS_1P)),
            (TetrisCommand::HardDrop, Vec::from(HARD_DROP_KEYS_1P)),
            (TetrisCommand::Right, Vec::from(RIGHT_KEYS_1P)),
            (TetrisCommand::Left, Vec::from(LEFT_KEYS_1P)),
            (TetrisCommand::Clockwise, Vec::from(CLOCKWISE_KEYS_1P)),
            (
                TetrisCommand::Counterclockwise,
                Vec::from(COUNTERCLOCKWISE_KEYS_1P),
            ),
            (TetrisCommand::HalfTurn, Vec::from(HALF_TURN_1P)),
            (TetrisCommand::Hold, Vec::from(HOLD_KEYS_1P)),
        ];

        Self::new(keys)
    }

    fn new_two_local(id: usize) -> Self {
        let keys = if id == 0 {
            [
                (TetrisCommand::SoftDrop, vec![FALL_KEYS_2P[0]]),
                (TetrisCommand::HardDrop, vec![HARD_DROP_KEYS_2P[0]]),
                (TetrisCommand::Right, vec![RIGHT_KEYS_2P[0]]),
                (TetrisCommand::Left, vec![LEFT_KEYS_2P[0]]),
                (TetrisCommand::Clockwise, vec![CLOCKWISE_KEYS_2P[0]]),
                (
                    TetrisCommand::Counterclockwise,
                    vec![COUNTERCLOCKWISE_KEYS_2P[0]],
                ),
                (TetrisCommand::HalfTurn, vec![HALF_TURN_2P[0]]),
                (TetrisCommand::Hold, vec![HOLD_KEYS_2P[0]]),
            ]
        } else {
            [
                (TetrisCommand::SoftDrop, vec![FALL_KEYS_2P[1]]),
                (TetrisCommand::HardDrop, vec![HARD_DROP_KEYS_2P[1]]),
                (TetrisCommand::Right, vec![RIGHT_KEYS_2P[1]]),
                (TetrisCommand::Left, vec![LEFT_KEYS_2P[1]]),
                (TetrisCommand::Clockwise, vec![CLOCKWISE_KEYS_2P[1]]),
                (
                    TetrisCommand::Counterclockwise,
                    vec![COUNTERCLOCKWISE_KEYS_2P[1]],
                ),
                (TetrisCommand::HalfTurn, vec![HALF_TURN_2P[1]]),
                (TetrisCommand::Hold, vec![HOLD_KEYS_2P[1]]),
            ]
        };
        Self::new(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_keys_doesnt_panic_for_absent_command() {
        let keybindings = PistonKeybindings::new([]);
        keybindings.get_keys(TetrisCommand::Hold);
    }
}
