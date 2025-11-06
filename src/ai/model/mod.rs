// AI Model management
// @ai-integration-specialist

pub mod loader;
pub mod registry;

/// Model metadata
#[derive(Debug)]
pub struct ModelMetadata {
    pub name: [u8; 64],
    pub version: u32,
    pub input_size: usize,
    pub output_size: usize,
}

/// AI Model
pub struct Model {
    pub metadata: ModelMetadata,
    pub weights: [u8; 4096], // Fixed size for kernel
}

impl Model {
    pub const fn new() -> Self {
        Model {
            metadata: ModelMetadata {
                name: [0; 64],
                version: 0,
                input_size: 0,
                output_size: 0,
            },
            weights: [0; 4096],
        }
    }
}
