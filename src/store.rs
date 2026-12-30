//! Keeps vectors in memory, each under its own id.

use std::collections::HashMap;

pub struct VectorStore {
    dimension: usize,
    vectors: HashMap<String, Vec<f32>>,
}

impl VectorStore {
    /// Creates an empty store for vectors with `dimension` numbers each.
    pub fn new(dimension: usize) -> Self {
        Self {
            dimension,
            vectors: HashMap::new(),
        }
    }

    /// Stores a vector under `id`, replacing any vector already there.
    ///
    /// Returns `false` and stores nothing if the vector has the wrong length.
    pub fn insert(&mut self, id: String, vector: Vec<f32>) -> bool {
        if vector.len() != self.dimension {
            return false;
        }
        self.vectors.insert(id, vector);
        true
    }

    /// Looks up the vector stored under `id`.
    pub fn get(&self, id: &str) -> Option<&Vec<f32>> {
        self.vectors.get(id)
    }

    /// Removes the vector stored under `id`.
    ///
    /// Returns `false` if there was nothing to remove.
    pub fn delete(&mut self, id: &str) -> bool {
        self.vectors.remove(id).is_some()
    }
}
