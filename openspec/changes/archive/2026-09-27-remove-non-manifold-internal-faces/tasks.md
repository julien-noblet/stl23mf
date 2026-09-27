# Tasks

## 1. Core Algorithm Implementation

- [x] 1.1 Implement `remove_non_manifold_sheets` in `src/repair/cleanup.rs` using manifold-edge patch decomposition and coplanar boundary criteria, and verify with unit tests in `src/repair/cleanup.rs`
- [x] 1.2 Update `RepairReport` in `src/repair/mod.rs` with `internal_faces_removed: usize` and wire `remove_non_manifold_sheets` into `RepairPipeline::apply`, verifying that `cargo test --lib` passes

## 2. CLI Reporting and Integration Verification

- [x] 2.1 Update CLI reporting in `src/main.rs` to display `internal_faces_removed` in the repair summary when non-zero, and verify the CLI format output
- [x] 2.2 Add integration tests in `tests/` asserting that `overhang-test.stl` converts with 18 internal faces removed and yields 0 open edges, and asserting `precision-block.stl` is unaffected; verify with `cargo test`
