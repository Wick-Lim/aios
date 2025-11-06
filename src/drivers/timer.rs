// Timer driver (PIT - Programmable Interval Timer)
// @driver-developer

use super::Driver;

pub struct TimerDriver {
    ticks: u64,
}

impl TimerDriver {
    pub const fn new() -> Self {
        TimerDriver { ticks: 0 }
    }

    pub fn tick(&mut self) {
        self.ticks += 1;
    }

    pub fn get_ticks(&self) -> u64 {
        self.ticks
    }
}

impl Driver for TimerDriver {
    fn init(&mut self) {
        // Timer initialization
        self.ticks = 0;
    }

    fn name(&self) -> &str {
        "PIT Timer"
    }
}
