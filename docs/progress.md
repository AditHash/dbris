# Progress

One row per finished or active task from [DBRIS_PLAN.md](../DBRIS_PLAN.md). Status is planned, in progress, blocked or verified. A task is verified only when its checks were run.

| Task | Status | Changed behavior | Checks run and outcome | Open risk | Next task |
|---|---|---|---|---|---|
| M0.1 | verified | The crate uses the 2024 edition and has a tested example in its documentation. | 2026-12-30, Windows, Rust 1.100.1: `cargo check`, `cargo test` (7 store tests, 1 doc test), format check and Clippy passed. | Not run on Linux. | M0.2 |
| M0.2 | verified | The README explains the project and its checks. Git ignores Python caches. No database code changed. | 2026-12-30, Windows, Rust 1.100.1: every command in the README passed. | Not run on Linux. There is no Python code in the checkout, so there are no Python checks to document. | M0.3 |

## Notes

- 2026-12-30: `VectorStore` was built before this plan was adopted. It uses text ids, replaces existing ids on insert and accepts `NaN`. The plan's M1 contract differs on all three.
- 2026-12-30: The Python prototype is in Git history at `b5f6021`. M0.3 expects it, so decide there whether to restore it as a maths reference or use hand-checked values.
