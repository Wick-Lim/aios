// Storage driver (ATA/AHCI)
// @driver-developer

use super::Driver;

pub struct StorageDriver {
    sector_size: usize,
}

impl StorageDriver {
    pub const fn new() -> Self {
        StorageDriver { sector_size: 512 }
    }

    pub fn read_sector(&self, lba: u64, buffer: &mut [u8]) -> Result<(), &'static str> {
        // TODO: Implement sector reading
        Err("Not implemented")
    }

    pub fn write_sector(&self, lba: u64, buffer: &[u8]) -> Result<(), &'static str> {
        // TODO: Implement sector writing
        Err("Not implemented")
    }
}

impl Driver for StorageDriver {
    fn init(&mut self) {
        // Initialize storage controller
    }

    fn name(&self) -> &str {
        "ATA Storage"
    }
}
