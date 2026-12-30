# Progress

One row per finished or active task from [DBRIS_PLAN.md](../DBRIS_PLAN.md). Status is planned, in progress, blocked or verified. A task is verified only when its checks were run.

| Task | Status | Changed behavior | Checks run and outcome | Open risk | Next task |
|---|---|---|---|---|---|
| M0.1 | verified | The crate uses the 2024 edition and has a tested example in its documentation. | 2026-12-30, Windows, Rust 1.100.1: `cargo check`, `cargo test` (7 store tests, 1 doc test), format check and Clippy passed. | Not run on Linux. | M0.2 |
| M0.2 | verified | The README explains the project and its checks. Git ignores Python caches. No database code changed. | 2026-12-30, Windows, Rust 1.100.1: every command in the README passed. | Not run on Linux. There is no Python code in the checkout, so there are no Python checks to document. | M0.3 |
| M0.3 | verified | Tests hold seven vector pairs with known cosine scores, plus the zero vector case. No database code changed. | 2026-12-30, Windows, Rust 1.100.1: `cargo test` (10 tests, 1 doc test), format check and Clippy passed. A wrong answer and a wrong formula each made the tests fail. | Not run on Linux. DBris has no similarity code to compare with these answers until M1.1. | M0.4 |

## Notes

- 2026-12-30: `VectorStore` was built before this plan was adopted. It uses text ids, replaces existing ids on insert and accepts `NaN`. The plan's M1 contract differs on all three.
- 2026-12-30: M0.3 uses hand-checked answers in Rust instead of pytest, because the Python prototype is no longer in the checkout. It remains in Git history at `b5f6021`. M1.6 compares results with NumPy, so decide there whether to bring Python back.
