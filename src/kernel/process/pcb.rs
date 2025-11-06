// Process Control Block
// @os-kernel-developer

use super::{Pid, ProcessState};

/// Process Control Block
#[derive(Debug)]
pub struct ProcessControlBlock {
    pub pid: Pid,
    pub state: ProcessState,
    pub priority: u8,
    // Stack pointer, registers, etc. will be added
}

impl ProcessControlBlock {
    pub fn new(pid: Pid) -> Self {
        ProcessControlBlock {
            pid,
            state: ProcessState::Ready,
            priority: 0,
        }
    }
}
