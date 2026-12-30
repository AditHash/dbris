//! DBris: a small vector database for learning.
//!
//! ```
//! use dbris::VectorStore;
//!
//! let mut store = VectorStore::new(3);
//! assert!(store.insert("cat".to_string(), vec![0.9, 0.1, 0.3]));
//! assert_eq!(store.get("cat"), Some(&vec![0.9, 0.1, 0.3]));
//! ```

mod store;

pub use store::VectorStore;
