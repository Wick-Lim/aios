// PS/2 Keyboard driver
// @driver-developer

use super::Driver;

pub struct KeyboardDriver {
    initialized: bool,
}

impl KeyboardDriver {
    pub const fn new() -> Self {
        KeyboardDriver {
            initialized: false,
        }
    }
}

impl Driver for KeyboardDriver {
    fn init(&mut self) {
        // Keyboard initialization is handled in interrupts.rs
        self.initialized = true;
    }

    fn name(&self) -> &str {
        "PS/2 Keyboard"
    }
}
