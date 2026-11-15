pub struct TetrisEngine {
    pub(super) fall_speed_divide: u64,
    pub(super) freeze: u64,
    pub(super) frame_counter: u64,
}
pub const FALL_SPEED_DIVIDE: u64 = 50;
pub const FREEZE: u64 = 50;

impl Default for TetrisEngine {
    fn default() -> Self {
        Self {
            fall_speed_divide: FALL_SPEED_DIVIDE,
            freeze: FREEZE,
            frame_counter: 0,
        }
    }
}

impl TetrisEngine {
    pub fn update(&mut self, clock: f64) {
        self.frame_counter = self.frame_counter.wrapping_add(1);
        // update the falling speed and freeze speed
        match clock {
            i if i <= 30.0 => {
                self.fall_speed_divide = 50;
                self.freeze = 50
            }
            i if i <= 60.0 => {
                self.fall_speed_divide = 40;
                self.freeze = 50
            }
            i if i <= 90.0 => {
                self.fall_speed_divide = 30;
                self.freeze = 50
            }
            i if i <= 120.0 => {
                self.fall_speed_divide = 20;
                self.freeze = 50
            }
            _ => {
                self.fall_speed_divide = 15;
                self.freeze = 50
            }
        }
    }
}
