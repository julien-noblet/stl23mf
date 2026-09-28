# Proposal: Advanced Mesh Repair Profiles (Medium, Extra, Ultra)

## Why

Complex 3D models (such as `Jet Pack.stl` with 6M+ triangles, composite CAD assemblies, or 3D scan meshes) frequently exhibit residual open boundary edges, degree $\ge 3$ non-manifold junctions, and disparate sub-shells that fail to heal under basic welding or naive fan triangulation. To guarantee clean, watertight 2-manifold 3MF export without open edges across all classes of defects, `stl23mf` requires an expanded, tiered repair progression with robust topological healing, adaptive boundary stitching, and volume-preserving voxel remeshing.

## What Changes

- **Upgrade `Medium` Repair Profile**: Integrate robust topological healing:
  - Universal degree $\ge 3$ non-manifold edge and T-junction decoupling.
  - Arbitrary-size boundary loop tracing with multi-loop (figure-8 / self-intersecting) decomposition.
  - 2D best-fit plane projection and Ear Clipping hole triangulation, replacing fragile fan triangulation.
- **Add `Extra` Repair Profile (`RepairLevel::Extra`)**:
  - Adaptive boundary gap stitching (zip-gap) for adjacent unaligned tessellations.
  - Intelligent open-shell pruning based on relative surface area threshold.
- **Add `Ultra` Repair Profile (`RepairLevel::Ultra`)**:
  - Preliminary QEM mesh decimation to prevent memory exhaustion on massive meshes (e.g. 6M+ facets).
  - Signed Distance Field (SDF) voxelization on sparse octree/block grids with 3D winding numbers.
  - Dual Contouring / Marching Cubes iso-surface extraction producing a mathematically guaranteed 100% watertight 2-manifold mesh.
- **CLI & Auto-Heal Escalation**:
  - Add `extra` and `ultra` options to `--repair <LEVEL>`.
  - Extend automatic repair escalation order: `None -> Light -> Medium -> Max -> Extra -> Ultra`.

## Capabilities

### Modified Capabilities
- `mesh-repair`: Update requirements for `Medium` profile (ear-clipping, degree >= 3 edge splitting), add requirements for `Extra` profile (edge stitching, open-shell pruning), and add requirements for `Ultra` profile (QEM decimation + SDF voxel remeshing).
- `cli-convert`: Update CLI arguments to accept `extra` and `ultra` repair profiles and support multi-tier interactive and auto-heal repair escalation.

## Impact

- **Mesh Repair Engine** (`src/repair/`): New ear-clipping hole capping, general non-manifold unsharing, edge stitching, and voxel remeshing modules.
- **CLI & Batch Processing** (`src/main.rs`, `src/batch.rs`): Parsing and escalation paths updated for `extra` and `ultra`.
- **Dependencies** (`Cargo.toml`): Evaluate minimal geometry/voxel helper dependencies or self-contained Rust implementations.
