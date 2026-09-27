# Tasks

## 1. Duplicate & Opposing Face Removal

- [x] 1.1 Implement `remove_duplicate_faces` in `src/repair/cleanup.rs` to detect and remove identical duplicate triangles as well as opposing back-to-back triangle pairs. Verify with unit tests in `cleanup.rs` using synthetic procedural triangle pairs.
- [x] 1.2 Integrate `remove_duplicate_faces` into `RepairPipeline::apply` in `src/repair/mod.rs` and update `RepairReport` with `duplicate_faces_removed`. Verify that `cargo test` passes.

## 2. Global Outward Normal Orientation

- [x] 2.1 Implement component-level signed volume calculation and inversion correction in `src/repair/normals.rs` so that closed shells with negative signed volume are flipped outward. Verify with a procedural unit test on an inverted cube mesh.
- [x] 2.2 Implement extreme vertex normal alignment in `src/repair/normals.rs` for open components. Verify with a procedural unit test on an inverted open box mesh.
- [x] 2.3 Update `RepairReport` and `RepairPipeline` to reflect flipped normals correctly when whole components are reoriented. Verify with `cargo test`.

## 3. Boundary Edge Loop Hole Capping

- [x] 3.1 Implement boundary loop extraction and fan/ear triangulation for small closed loops ($3 \le k \le 64$ degree-1 edges) in `src/repair/cleanup.rs`. Verify with a procedural unit test capping a missing face on a unit cube.
- [x] 3.2 Wire hole capping into `RepairPipeline::apply` and update `RepairReport` with `holes_capped`. Verify that connected surface continuity is maintained.

## 4. Synthetic Verification & Guardrails

- [x] 4.1 Add an end-to-end integration test in `tests/integration_repair.rs` covering a synthetic composite model with duplicates, inverted shells, and open boundary loops, verifying it exports valid watertight/clean 3MF geometry.
- [x] 4.2 Run the full test suite (`cargo test`) and verify repository status (`git status`) to guarantee that `Jet Pack.stl` or any private user files are never tracked, added, or referenced in tests or git commits.
