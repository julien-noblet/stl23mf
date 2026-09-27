# Proposal

## Why

Certain STL models (such as `overhang-test.stl` and CAD models created with overlapping features without boolean union) contain internal 2D sheets/ribs whose boundary edges connect to the outer solid shell. After vertex welding, these internal sheets create non-manifold edges of degree >= 3 that downstream 3D printing slicers (PrusaSlicer, Bambu Studio, OrcaSlicer) cannot pair with opposite directed faces, reporting them as open edges (e.g. 34 open edges). Removing these non-manifold internal sheets restores closed, watertight 2-manifold surfaces without altering the exterior shell geometry.

## What Changes

- Add automatic detection and removal of non-manifold internal sheets/fins during the repair pipeline (in `RepairLevel::Light`).
- A non-manifold internal sheet is identified as a connected component of triangles linked by manifold edges where the component forms an open sheet (all constituent triangles are coplanar or have no enclosed volume) and all of its boundary edges connect to non-manifold edges (edge degree >= 3) in the enclosing mesh.
- Prune isolated or unreferenced vertices after internal sheet removal via `compact_vertices`.
- Update `RepairReport` to record the count of non-manifold internal faces removed (`internal_faces_removed`).
- Add integration tests verifying that `overhang-test.stl` converts to a clean 3MF with 0 open edges (`manifold = yes`).

## Capabilities

### Modified Capabilities
- `mesh-repair`: Add requirement for non-manifold internal face removal and include internal face count in repair diagnostics report.

## Impact

- `src/repair/cleanup.rs` / `src/repair/mod.rs`: Add `remove_non_manifold_sheets` function and update `RepairPipeline::apply` and `RepairReport`.
- CLI output: Display removed internal face count if non-zero.
- No breaking API changes; existing valid meshes are unaffected.
