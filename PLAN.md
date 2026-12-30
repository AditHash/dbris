# Learning roadmap

This is a hobby project. Understand each component before adding another.

- v0.1.0: Store, get and delete vectors in memory.
- v0.2.0: Similarity and exact top-k search.
- v0.3.0: Save to disk and load.
- v0.4.0: Metadata and filters.
- Later: HNSW, for fast approximate search.

Use Rust's standard library initially. Do not replace the learning components with an existing database or vector search library.

Use version-only branches for active development. Start each version from the preceding completed version.

## v0.1.0 lessons

- [ ] Lesson 1: `insert`, rejecting vectors of the wrong length
- [ ] Lesson 2: `get`
- [ ] Lesson 3: `delete`
