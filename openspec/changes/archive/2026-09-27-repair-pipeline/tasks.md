# Tasks: Mesh Repair Pipeline and Topological Healing

## 1. Vertex Welding & Deduplication

- [x] 1.1 Implement spatial grid vertex welding in `src/repair/welding.rs` merging vertices within tolerance epsilon and remapping face indices — verify with unit tests on coincident and near-coincident vertices.
- [x] 1.2 Implement vertex compaction removing unreferenced vertices from `Mesh` — verify with unit tests ensuring unused vertices are removed and indices are updated.

## 2. Degenerate Faces & Normal Healing

- [x] 2.1 Implement degenerate face removal in `src/repair/cleanup.rs` discarding zero-area and collapsed triangles — verify with unit tests on collapsed triangles.
- [x] 2.2 Implement normal orientation propagation in `src/repair/normals.rs` across shared manifold edges via BFS traversal — verify with unit tests on adjacent triangles with opposite winding.

## 3. Repair Pipeline & CLI Integration

- [x] 3.1 Implement `RepairPipeline` and `RepairReport` in `src/repair/mod.rs` orchestrating healing passes and collecting diagnostics — verify with unit tests checking cumulative statistics.
- [x] 3.2 Update CLI in `src/main.rs` with `--repair` and `--weld-tolerance` options — verify with integration test in `tests/integration_repair.rs` executing end-to-end mesh healing on a flawed model.
