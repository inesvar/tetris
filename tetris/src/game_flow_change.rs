use serde::{Deserialize, Serialize};

/// Indicates whether the player commands lead the game to pause, resume, restart or no.
/// The GameOver variant is only used for remote players.
#[derive(Serialize, Deserialize, Debug, PartialEq, Copy, Clone)]
pub enum GameFlowChange {
    Restart,
    Resume,
    Pause,
    GameOver,
}
