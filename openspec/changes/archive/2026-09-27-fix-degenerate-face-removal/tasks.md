# Tasks

## 1. Degenerate Face Cleanup Refinement

- [x] 1.1 Update `remove_degenerate_faces` in `src/repair/cleanup.rs` to purge collapsed-index triangles while preserving non-collapsed surface triangles, and update unit tests

## 2. Regression Testing and Verification

- [x] 2.1 Add regression tests verifying that connected collinear faces are preserved with 0 open edges and verifying `precision-block.stl` converts without open edges
- [x] 2.2 Verify that all existing unit and integration tests pass with `cargo test`
