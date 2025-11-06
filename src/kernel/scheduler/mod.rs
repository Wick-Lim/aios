// AI-Enhanced Scheduler
// @scheduler-optimizer

pub mod ai_scheduler;
pub mod predictor;

/// Scheduler interface
pub trait Scheduler {
    fn schedule(&mut self) -> Option<u64>; // Returns next PID to run
    fn add_task(&mut self, pid: u64, priority: u8);
    fn remove_task(&mut self, pid: u64);
}
