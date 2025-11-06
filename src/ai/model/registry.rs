// Model registry for managing loaded models
// @ai-integration-specialist

use super::Model;

pub struct ModelRegistry {
    models: [Option<Model>; 16], // Support up to 16 models
}

impl ModelRegistry {
    pub const fn new() -> Self {
        ModelRegistry {
            models: [const { None }; 16],
        }
    }

    pub fn register(&mut self, model: Model) -> Result<usize, &'static str> {
        // TODO: Register model and return ID
        Err("Not implemented")
    }

    pub fn get(&self, id: usize) -> Option<&Model> {
        if id < self.models.len() {
            self.models[id].as_ref()
        } else {
            None
        }
    }
}
