# Proposal

## Why

When converting certain CAD STL models (such as `precision-block.stl`), the mesh is originally a closed 2-manifold surface with 0 open edges. However, after running the repair pipeline, the model is reported by slicers (such as Bambu Studio / PrusaSlicer) as broken with 11 open edges.

Investigation revealed that `remove_degenerate_faces` unconditionally deleted 5 zero-area collinear triangles (where 3 distinct vertices happen to lie along a single edge line). Because these triangles share edges with adjacent triangles, naively deleting them punctures holes in the surface, turning a watertight solid into a broken mesh with 11 open boundary edges.

## What Changes

- **Preserve Manifoldness in Degenerate Face Removal**:
  - Restrict `remove_degenerate_faces` to remove collapsed-index triangles (triangles with fewer than 3 distinct vertex indices, e.g. `v1 == v2 || v2 == v3 || v3 == v1`), avoiding tearing holes in valid topological meshes where collinear slivers are connected to neighboring faces.
  - Collinear triangles with 3 distinct indices are preserved so that edges remain paired and the mesh remains watertight.
- **Verification on Real-World CAD Model**:
  - Add an automated regression test with `precision-block.stl` (or synthetic equivalent of collinear slivers connected to adjacent faces) ensuring zero open edges and zero holes created during light repair.

## Capabilities

### Modified Capabilities
- `mesh-repair`: Update `Requirement: Degenerate Face Removal` to specify that degenerate face removal purges collapsed-index triangles while preserving surface integrity and avoiding the introduction of open edges from connected collinear slivers.

## Impact

- `src/repair/cleanup.rs`: Update `remove_degenerate_faces` to avoid naively discarding connected non-collapsed collinear faces that would create boundary holes.
- Mesh quality: Models like `precision-block.stl` convert to 3MF with 0 open edges and full manifold watertightness.
