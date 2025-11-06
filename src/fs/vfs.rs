// Virtual File System abstraction layer
// @filesystem-developer

/// File handle
#[derive(Debug)]
pub struct File {
    pub name: [u8; 256],
    pub size: u64,
    pub position: u64,
}

/// Directory entry
#[derive(Debug)]
pub struct Directory {
    pub name: [u8; 256],
    pub entries: [Option<File>; 64],
}

/// File system trait
pub trait FileSystem {
    fn open(&mut self, path: &str) -> Result<File, &'static str>;
    fn read(&mut self, file: &mut File, buffer: &mut [u8]) -> Result<usize, &'static str>;
    fn write(&mut self, file: &mut File, buffer: &[u8]) -> Result<usize, &'static str>;
    fn close(&mut self, file: File);
}

/// Virtual File System
pub struct VFS {
    // TODO: Hold multiple file system implementations
}

impl VFS {
    pub const fn new() -> Self {
        VFS {}
    }
}
