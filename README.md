# DBris

A hobby project for learning how vector databases work by building one from scratch in Rust. Not intended for production.

DBris was previously called NavXDB. It restarted from an empty Rust crate, and the earlier Python and Rust versions remain in Git history.

## Status

v0.1.0 stores, gets and deletes vectors in memory. There is no search yet, and data is lost when the program exits. See [DBRIS_PLAN.md](DBRIS_PLAN.md) for the roadmap.

## Run the tests

Install Rust using [rustup](https://rustup.rs), then run:

```sh
cargo test
```
