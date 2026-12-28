use core::fmt;

/// Commands received by [TetrisPlayer](super::TetrisPlayer).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum TetrisCommand {
    Right,
    Left,
    SoftDrop,
    HardDrop,
    Clockwise,
    Counterclockwise,
    HalfTurn,
    /// Put the **Tetromino in Play** in the **Hold Queue**
    /// (a new tetromino will automatically be moved to its starting position).
    Hold,
}

impl fmt::Display for TetrisCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TetrisCommand::Right => "Right",
            TetrisCommand::Left => "Left",
            TetrisCommand::SoftDrop => "Soft Drop",
            TetrisCommand::HardDrop => "Hard Drop",
            TetrisCommand::Clockwise => "Rotate Clockwise",
            TetrisCommand::Counterclockwise => "Rotate Counterclockwise",
            TetrisCommand::HalfTurn => "Rotate Half Turn",
            TetrisCommand::Hold => "Hold Tetromino",
        })
    }
}

impl TetrisCommand {
    /// All [TetrisCommand]s.
    pub const ALL: [TetrisCommand; 8] = [
        TetrisCommand::Right,
        TetrisCommand::Left,
        TetrisCommand::SoftDrop,
        TetrisCommand::Clockwise,
        TetrisCommand::Counterclockwise,
        TetrisCommand::HalfTurn,
        TetrisCommand::HardDrop,
        TetrisCommand::Hold,
    ];

    const HAS_AUTO_REPEAT: [TetrisCommand; 3] = [
        TetrisCommand::Right,
        TetrisCommand::Left,
        TetrisCommand::SoftDrop,
    ];

    /// Whether the [TetrisCommand] should be repeated on a long key press.
    pub fn has_auto_repeat(&self) -> bool {
        Self::HAS_AUTO_REPEAT.contains(self)
    }

    /// When opposing auto repeating [TetrisCommand]s are pressed down at the same time,
    /// only the last one pressed down is taken into account.
    ///
    /// see Guideline 5.2 Auto-Repeat
    pub fn opposite_auto_repeat_command(&self) -> Option<TetrisCommand> {
        match self {
            TetrisCommand::Left => Some(TetrisCommand::Right),
            TetrisCommand::Right => Some(TetrisCommand::Left),
            _ => None,
        }
    }

    pub(super) fn score(&self) -> u32 {
        match self {
            TetrisCommand::HardDrop => 2,
            TetrisCommand::SoftDrop => 1,
            _ => 0,
        }
    }
}
