# DBris

A hobby project for learning how vector databases work by building one from scratch in Rust. Not intended for production.

## Status

DBris can store, get and delete vectors in memory. There is no search yet, and data is lost when the program exits.

- [DBRIS_PLAN.md](DBRIS_PLAN.md) lists the planned work.
- [docs/progress.md](docs/progress.md) records what is finished and how it was checked.

## Run the checks

Install Rust using [rustup](https://rustup.rs), then run these from the project folder:

```sh
cargo test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

- `cargo test` runs the tests and the code examples in the documentation.
- `cargo fmt` checks the formatting.
- `cargo clippy` looks for common mistakes.

## History

DBris was previously called NavXDB and began as a Python prototype. The earlier Python and Rust versions remain in Git history.
