// FAT32 file system implementation
// @filesystem-developer

use super::vfs::{File, FileSystem};

/// FAT32 Boot Sector
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct Fat32BootSector {
    pub jump_boot: [u8; 3],
    pub oem_name: [u8; 8],
    pub bytes_per_sector: u16,
    pub sectors_per_cluster: u8,
    pub reserved_sectors: u16,
    pub num_fats: u8,
    // ... more fields
}

pub struct Fat32FileSystem {
    boot_sector: Option<Fat32BootSector>,
}

impl Fat32FileSystem {
    pub const fn new() -> Self {
        Fat32FileSystem {
            boot_sector: None,
        }
    }

    pub fn mount(&mut self) -> Result<(), &'static str> {
        // TODO: Read and parse boot sector
        Err("Not implemented")
    }
}

impl FileSystem for Fat32FileSystem {
    fn open(&mut self, path: &str) -> Result<File, &'static str> {
        // TODO: Implement file opening
        Err("Not implemented")
    }

    fn read(&mut self, file: &mut File, buffer: &mut [u8]) -> Result<usize, &'static str> {
        // TODO: Implement file reading
        Ok(0)
    }

    fn write(&mut self, file: &mut File, buffer: &[u8]) -> Result<usize, &'static str> {
        // TODO: Implement file writing
        Err("Read-only for now")
    }

    fn close(&mut self, _file: File) {
        // TODO: Implement file closing
    }
}
