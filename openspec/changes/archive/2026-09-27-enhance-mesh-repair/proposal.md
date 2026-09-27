# Proposal: Enhanced Mesh Repair & Non-Manifold Defect Healing

## Why

Complex meshes converted from STL to 3MF (such as models composed of multiple intersecting shells or assemblies) often contain severe non-manifold defects: duplicate/overlapping triangles, disconnected shells, inverted surface components, and thousands of unstitched boundary edges. When loaded into slicers such as PrusaSlicer, these converted 3MF files are flagged with non-manifold errors, open edge warnings, and display slicing defects (missing infill or invalid void regions) because 3MF importers expect clean geometry and do not execute raw STL auto-repair passes.

To produce clean, sliceable 3MF models without lowering mesh resolution (weld tolerance collapse must only be a last resort), `stl23mf` requires enhanced mesh repair capabilities: duplicate face elimination, component-level outward normal orientation via signed volume analysis, and topological boundary loop stitching.

Note: User test files (such as `Jet Pack.stl`) are strictly private and MUST NOT be distributed, committed to git, or referenced as test assets. All automated testing must use synthetic, procedurally constructed meshes reproducing specific defect topologies.

## What Changes

- **Duplicate & Opposing Face Elimination**: Detect and remove duplicate triangles (identical vertices in the same winding order) and opposing face pairs (identical vertices in opposite winding order) to reduce edge degrees toward manifold degree 2.
- **Signed Volume & Outward Normal Orientation**: Compute the signed volume for each closed connected component to determine if the shell is inverted ($V < 0$), flipping all faces when needed. For open components, use extreme vertex normal testing to ensure consistent outward orientation.
- **Boundary Edge Loop Capping & Stitching**: Identify open boundary edge loops (degree 1) and triangulate closed planar or small holes without collapsing vertex resolution.
- **Testing Guardrails**: All new tests must use synthetic, procedural meshes (e.g. inverted cubes, duplicate facet pairs, punctured shells). Private user assets must remain strictly excluded.

## Capabilities

### New Capabilities
*(None - existing `mesh-repair` capability is extended)*

### Modified Capabilities
- `mesh-repair`: Add requirements for duplicate face removal, component signed-volume outward orientation unification, and boundary loop hole capping.

## Impact

- `src/repair/cleanup.rs`: Extend cleanup passes with duplicate face removal.
- `src/repair/normals.rs`: Add signed volume calculation and component-level outward orientation validation.
- `src/repair/mod.rs`: Update `RepairReport` to track removed duplicate faces and capped hole loops.
- `tests/`: Add synthetic unit and integration tests without including any private user STL files.
