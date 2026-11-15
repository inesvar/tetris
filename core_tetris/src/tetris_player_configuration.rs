use super::BagType;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
/// Configuration of [super::TetrisPlayer]
pub struct TetrisPlayerConfiguration {
    /// **Next Queue** size.
    pub next_queue_size: usize,
    /// [BagType].
    pub tetromino_bag_type: BagType,
}

impl TetrisPlayerConfiguration {
    /// Create new [TetrisPlayerConfiguration].
    pub fn new(next_queue_size: usize, tetromino_bag_type: BagType) -> Self {
        Self {
            next_queue_size,
            tetromino_bag_type,
        }
    }

    /// Create a [TetrisPlayerConfiguration] using [BagType::NoBag] and a **Next Queue** of 6 slots.
    pub fn without_tetromino_bag() -> Self {
        Self {
            tetromino_bag_type: BagType::NoBag,
            ..Self::default()
        }
    }
}

impl Default for TetrisPlayerConfiguration {
    fn default() -> Self {
        Self::new(6, BagType::default())
    }
}
