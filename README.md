# DBris

DBris is a small vector database being built from scratch in Rust to learn how vector storage, similarity search, and indexing work. It uses only the Rust standard library.

**v0.1.0 supports in-memory storage and lookup by ID.** You can retrieve the vector for `"cat"` if you know its ID. Finding the closest vectors to a query comes next. Data disappears when the store is dropped or the process exits.

## Quick start

Install [Rust and Cargo](https://rustup.rs/), then clone the repository and run the tests.

```sh
git clone https://github.com/AditHash/dbris.git
cd dbris
cargo test
```

DBris is a Rust library. You can run it locally without a database server or an embedding model.

## Store and retrieve a vector

Create an `examples` directory in the repository root and save the following code as `examples/basic.rs`. The three numbers are sample values chosen to make the behavior easy to check.

```rust
use dbris::VectorStore;

fn main() {
    let mut store = VectorStore::new(3);

    // Every vector in this store must have three components.
    assert!(store.insert("cat".to_string(), vec![0.9, 0.1, 0.3]));

    // A rejected replacement leaves the original vector intact.
    assert!(!store.insert("cat".to_string(), vec![0.4, 0.2]));

    if let Some(vector) = store.get("cat") {
        println!("cat: {vector:?}");
    }

    assert!(store.delete("cat"));
    assert!(store.get("cat").is_none());
}
```

Run the example from the repository root.

```sh
cargo run --example basic
```

Expected output

```text
cat: [0.9, 0.1, 0.3]
```

## How the store works

Each [`VectorStore`](src/store.rs) holds a fixed dimension and a `HashMap<String, Vec<f32>>`. IDs are unique within a store. Inserting a valid vector under an existing ID replaces the previous value.

| Operation | Behavior |
| --- | --- |
| `VectorStore::new(dimension)` | Creates an empty store with the specified vector length. |
| `insert(id, vector)` | Takes ownership of a `String` and a `Vec<f32>`. Returns `true` on success or `false` if the length is wrong. |
| `get(id)` | Accepts a borrowed `&str` and returns `Option<&Vec<f32>>`. A lookup borrows the stored vector without copying it. |
| `delete(id)` | Accepts a borrowed `&str`. Returns `true` if it removed a vector or `false` if the ID was missing. |

The [integration tests](tests/store.rs) cover successful writes, invalid dimensions, replacement, missing IDs, and deletion without disturbing other entries.

## Run the checks

GitHub runs these on Linux and Windows for every push and pull request. Run them from the repository root.

```sh
cargo test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Roadmap

| Version | Goal | Status |
| --- | --- | --- |
| v0.1.0 | Store, retrieve, and delete vectors by ID | Implemented |
| v0.2.0 | Score similarity and return the exact top-k matches | Next |
| v0.3.0 | Save a store to disk and load it again | Planned |
| v0.4.0 | Attach metadata and filter results | Planned |
| Later | Explore approximate nearest-neighbor search with HNSW | Planned |

See [DBRIS_PLAN.md](DBRIS_PLAN.md) for the detailed plan and [docs/progress.md](docs/progress.md) for what is finished and how it was checked. DBris is an educational project and is not ready for production use.

## Project history

DBris began as NavXDB. The current implementation started from an empty Rust crate. Earlier Python and Rust experiments remain in the Git history.
