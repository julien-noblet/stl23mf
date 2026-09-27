# Tasks

## 1. Manifold Health Diagnostics

- [x] 1.1 Implement `MeshHealth` diagnostic struct in `src/repair/` computing edge degrees (degree 1 open, degree 2 manifold, degree >= 3 non-manifold), watertight status, and component counts; verify with unit tests on cube and non-manifold test meshes.
- [x] 1.2 Implement formatting methods for `MeshHealth` supporting compact summary, detailed verbose block, and defect warnings; verify with unit tests.

## 2. Incremental Repair Escalation

- [x] 2.1 Implement delta escalation functions in `RepairPipeline` allowing in-place progression (`Light` -> `Medium` -> `Max`) without repeating earlier welding or duplicate face passes; verify with unit tests.
- [x] 2.2 Implement escalation to QEM simplification (`Max` -> `Simplify`) with automatic post-simplification realignment; verify with unit tests.

## 3. CLI Arguments and Interactive Escalation

- [x] 3.1 Update `Cli` struct in `src/main.rs` with `--auto-heal`, `--non-interactive`, and count-based `-v` (`ArgAction::Count`); verify CLI parsing with unit tests.
- [x] 3.2 Implement the interactive escalation loop in `src/main.rs` for single-file conversion, prompting `[y/N]` when non-manifold unless `--auto-heal` or `--non-interactive` is active; verify with simulated inputs.
- [x] 3.3 Integrate escalation and manifold reporting into `src/batch.rs`, prompting per non-manifold file unless automated, and adding manifold status to the summary table; verify batch processing tests.

## 4. Integration Verification

- [x] 4.1 Execute full test suite including end-to-end CLI runs on watertight and corrupted STL/3MF test files verifying verbosity output levels and exit behavior with `cargo test`.
