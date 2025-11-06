// PCI bus driver
// @driver-developer

/// PCI device
#[derive(Debug)]
pub struct PciDevice {
    pub bus: u8,
    pub device: u8,
    pub function: u8,
    pub vendor_id: u16,
    pub device_id: u16,
}

impl PciDevice {
    pub fn enumerate() -> [Option<PciDevice>; 256] {
        // TODO: Enumerate PCI devices
        [const { None }; 256]
    }
}
