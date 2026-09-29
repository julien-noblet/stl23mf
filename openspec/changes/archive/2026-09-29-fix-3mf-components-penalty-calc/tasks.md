# Tasks

## 1. 3MF Component Assembly & Affine Transform Support

- [x] 1.1 Implement 4x3 affine transform matrix parsing and vertex transformation helper in `src/io/threemf.rs` and verify with unit tests covering identity, translation, scaling, and rotation matrices.
- [x] 1.2 Update `parse_model_xml` in `src/io/threemf.rs` to parse `<components>` and child `<component>` tags (including `objectid` and `transform` attributes), alongside `<build><item>` transforms. Verify with unit tests.
- [x] 1.3 Implement recursive component resolution with cycle detection in `src/io/threemf.rs` to assemble composite objects into a unified `Mesh`. Verify by loading `Airbrush_Cleaner_Generic_Chinese.3mf` and asserting non-zero vertices and triangles.

## 2. Topological Penalty Safeguards & Formatting

- [x] 2.1 Update `MeshHealth::is_strictly_better` in `src/repair/diagnostics.rs` so candidates with `total_edges == 0` are strictly disqualified and never preferred over valid meshes or on ties. Verify with unit tests.
- [x] 2.2 Implement `MeshHealth::format_penalty(&self) -> String` (or `format_penalty_score(score: usize) -> String`) in `src/repair/diagnostics.rs` that renders `usize::MAX` as `"disqualified"` instead of raw `18446744073709551615`. Verify with unit tests.

## 3. CLI & Batch Pipeline Safeguards and Integration Verification

- [x] 3.1 Update single-file conversion (`src/main.rs`) and batch processing (`src/batch.rs`) to bypass repair escalation when `mesh.triangle_count() == 0 || health.total_edges == 0`, and use `health.format_penalty()` in rollback diagnostic messages. Verify with CLI integration tests.
- [x] 3.2 Execute conversion and auto-healing on `Airbrush_Cleaner_Generic_Chinese.3mf` via `cargo run -- ... --auto-heal` and verify the model repairs cleanly without infinite penalty rollback loops.
