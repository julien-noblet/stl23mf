# Design

## Context

See `proposal.md` for background and problem motivation.
Currently, `RepairPipeline::apply` performs:
1. `weld_vertices`
2. `remove_degenerate_faces`
3. `compact_vertices`
4. `unify_normals`

When models have internal overlapping bodies or rib partitions (such as `overhang-test.stl`), vertex welding connects them at the perimeter, forming non-manifold edges with 3 to 6 incident triangles. Downstream slicers fail to pair these directed edges and report them as open edges.

## Goals / Non-Goals

**Goals:**
- Detect and remove 2D planar internal sheets whose boundaries connect exclusively to multi-incident (non-manifold) edges.
- Ensure the remaining surface shell has all its multi-incident edges reduced to degree 2 (2-manifold).
- Run automatically within `RepairLevel::Light`.
- Record and report `internal_faces_removed` in `RepairReport` and CLI output.

**Non-Goals:**
- Full 3D CSG boolean operations or voxelized re-meshing.
- Modifying valid 2-manifold surfaces or curved solid parts.

## Decisions

### Decision 1: Manifold-edge patch decomposition
- We partition the mesh triangles into connected components (patches) using only manifold edges (edges where `incident_triangles.len() == 2`).
- Rationale: Manifold patches group triangles that already form continuous surfaces. Internal ribs/sheets are separated from the outer shell because they meet the shell along non-manifold edges (`incident_triangles.len() >= 3`).

### Decision 2: Coplanar non-manifold sheet criterion
- A component $C$ is identified as an internal sheet and marked for removal if:
  1. All triangles in $C$ are coplanar (their face unit normals have dot product $\ge 1 - 10^{-3}$).
  2. $C$ has at least one boundary edge, and EVERY boundary edge of $C$ has mesh degree $\ge 3$ (non-manifold).
- Rationale: Removing such a sheet decreases the degree of its boundary edges from $N$ to $N - 1$ (where $N \ge 3$, so $N - 1 \ge 2$). It creates zero boundary holes (degree 1 edges) and cleans up non-manifold junctions. Shell components contain multiple planes (walls and roofs) or connect to edges of degree 2, preventing accidental removal.

### Decision 3: Pipeline placement
- Execute `remove_non_manifold_sheets` after `weld_vertices` and `remove_degenerate_faces`, but before `compact_vertices` and `unify_normals`.
- Rationale: Vertices orphaned by removed internal sheets are cleanly purged by `compact_vertices`, and `unify_normals` can then traverse the healed 2-manifold edges smoothly.

## Risks / Trade-offs

- **[Risk]** Accidental removal of thin planar structures.
  - **Mitigation**: Requiring all boundary edges to be non-manifold (`degree >= 3`) ensures that only structures meeting an existing multi-way intersection are eligible. Standalone thin walls with free boundaries (degree 1) or manifold boundaries (degree 2) will never be removed.
