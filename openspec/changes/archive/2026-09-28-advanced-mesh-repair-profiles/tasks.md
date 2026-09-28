# Tasks: Advanced Mesh Repair Profiles (Medium, Extra, Ultra)

## 1. Robust Topological Repair (Medium Profile)

- [x] 1.1 Implement boundary loop decomposition to split pinched/figure-8 self-touching boundary loops into simple cycles and verify with unit tests in `src/repair/cleanup.rs`.
- [x] 1.2 Implement covariance best-fit plane projection and 2D Ear Clipping polygon hole triangulation replacing fan triangulation in `src/repair/cleanup.rs` and verify with unit tests on concave and large perimeter loops.
- [x] 1.3 Implement universal non-manifold edge decoupling for degree $\ge 3$ and T-junctions by vertex duplication in `src/repair/cleanup.rs` and verify with unit tests.
- [x] 1.4 Update `RepairLevel::Medium` and `escalate_to_medium` in `src/repair/mod.rs` to run the new decoupling and ear-clipping routines, verifying with regression tests.

## 2. Hybrid Adaptive Boundary Stitching (Extra Profile)

- [x] 2.1 Add `RepairLevel::Extra` to `src/repair/mod.rs` and update level parsing and display implementations.
- [x] 2.2 Implement adaptive boundary edge stitching (`zip_gap_stitch` / `stitch_boundary_gaps`) that connects adjacent open boundaries across narrow seam gaps and verify with unit tests on disconnected abutting shells.
- [x] 2.3 Implement open-shell relative surface area pruning to discard residual non-closing open surface fragments below 0.1% total area and verify with unit tests.
- [x] 2.4 Implement `escalate_to_extra` in `RepairPipeline` and verify integration with incremental escalation.

## 3. Volumetric Reconstruction (Ultra Profile)

- [x] 3.1 Add `RepairLevel::Ultra` to `src/repair/mod.rs` and update CLI arguments and documentation.
- [x] 3.2 Implement fast direct narrow-band rasterization for the Ultra pipeline to eliminate memory explosion and freeze on massive input meshes.
- [x] 3.3 Implement narrow-band Signed Distance Field (SDF) voxelization with outer 3D flood fill and boundary isolation.
- [x] 3.4 Implement Marching Cubes iso-surface polygonization with canonical edge vertex sharing producing guaranteed watertight 2-manifold output and verify with synthetic non-manifold tests.

## 4. CLI Escalation & End-to-End Validation

- [x] 4.1 Update CLI parser, interactive escalation prompt, and `--auto-heal` in `src/main.rs` and `src/batch.rs` to support the full ladder: `None -> Light -> Medium -> Max -> Extra -> Ultra`.
- [x] 4.2 Validate end-to-end conversion and manifold health on `Forearm.stl` and `Jet Pack.stl`, verifying 0 open boundary edges and 0 non-manifold edges.
- [x] 4.3 Run the full test suite (`cargo test`) to ensure zero regressions across CLI and repair unit tests.
