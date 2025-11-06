// Device drivers
// @driver-developer

pub mod keyboard;
pub mod timer;
pub mod pci;
pub mod storage;

/// Driver interface
pub trait Driver {
    fn init(&mut self);
    fn name(&self) -> &str;
}
