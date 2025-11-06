// Command-line interface
// @nlp-interface-developer

pub struct CommandLineInterface {
    buffer: [u8; 1024],
    position: usize,
}

impl CommandLineInterface {
    pub const fn new() -> Self {
        CommandLineInterface {
            buffer: [0; 1024],
            position: 0,
        }
    }

    pub fn process_input(&mut self, input: u8) {
        // TODO: Process keyboard input
    }

    pub fn execute_command(&self) {
        // TODO: Execute buffered command
    }
}
