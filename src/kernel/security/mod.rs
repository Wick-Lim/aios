// Security subsystem
// @security-agent

pub mod permissions;
pub mod audit;

/// Security context for processes
#[derive(Debug, Clone, Copy)]
pub struct SecurityContext {
    pub uid: u32,
    pub gid: u32,
    pub capabilities: u64,
}
