# Design: Repair Medium and Seam Splitting

## Context

See `proposal.md` for motivation. Currently, `stl23mf` provides `none`, `light`, and `max` repair profiles. `RepairLevel::Max` automatically falls back to QEM simplification whenever residual defects remain, which damages meshes with non-manifold edges.

## Goals / Non-Goals

**Goals:**
- Provide a non-destructive `RepairLevel::Medium` that cleans orphan floating faces and splits degree-4 seams.
- Decouple simplification from repair profiles so that decimation only runs when explicitly requested.
- Provide clean 2-manifold output for multi-shell/touching CAD parts like `Forearm.stl` so slicers (PrusaSlicer, Bambu Studio) report 0 open edges.
- Lock boundary and non-manifold vertices during QEM decimation to preserve seam topology.

**Non-Goals:**
- Boolean union/merging of overlapping solid volumes (we split the touching seams into disjoint 2-manifold shells instead).
- Modifying mesh vertex coordinates during repair (vertex positions remain unaltered).

## Decisions

### 1. Seam Splitting Algorithm (`split_tangent_seams`)
- **Problem**: When two shells touch along an edge, 4 triangles meet at the edge. Slicers fail to pair all 4 half-edges and mark 2 as open edges.
- **Approach**:
  1. Map undirected edges `(u, v)` with $u < v$ to their incident triangles and directed traverse direction.
  2. Filter for degree-4 edges where exactly 2 triangles traverse $u \to v$ and 2 traverse $v \to u$.
  3. Decompose the incident triangles into two consistent opposing pairs $(T_A^+, T_A^-)$ and $(T_B^+, T_B^-)$ based on surface continuity / coplanar angle matching.
  4. For pair B, duplicate vertex $u$ to $u'$ and $v$ to $v'$ (with identical coordinates), and remap the vertex indices of $T_B^+$ and $T_B^-$ to $u'$ and $v'$.
  5. Compact vertices at the end of the pass.
- **Alternatives considered**:
  - *Keep degree 4 and rely on 3MF object groups*: 3MF allows multiple components, but in a single `<mesh>` slicers still enforce 2-manifold edges.
  - *Perform volumetric CSG*: Extremely expensive, prone to numerical stability errors on curved meshes.

### 2. Disconnected Orphan Island Removal (`prune_orphan_islands`)
- **Problem**: Floating stray triangles or micro-slivers (e.g. triangle 38460 in `Forearm.stl`) produce open edges that hole-capping cannot seal.
- **Approach**:
  1. Build an adjacency graph of triangles connected by shared edges.
  2. Identify connected components using Breadth-First Search (BFS).
  3. If a component contains $\le \text{min\_faces}$ (default 4) and there are larger components in the mesh, mark its triangles for deletion.
  4. Retain components exceeding the threshold and compact the vertex buffer.
- **Alternatives considered**:
  - *Area-based pruning*: Calculating 3D surface area adds overhead; face-count threshold is fast and directly eliminates single-facet noise.

### 3. Decoupling Simplification from `RepairPipeline`
- **Problem**: `RepairLevel::Max` triggering simplification as a fallback violates user expectations of non-destructive conversion.
- **Approach**:
  - In `RepairPipeline::apply`, remove `is_massive` and `has_defects` triggers for simplification.
  - Simplification is only invoked if `self.simplify_options.is_some()`.
  - When `--simplify` is passed without value, CLI defaults to `SimplifyPreset::ExtraHigh`.

### 4. Topological Safety in QEM Decimation (`simplify.rs`)
- **Problem**: Collapsing edges adjacent to degree-4 seams creates unbalanced `(3, 1)` winding.
- **Approach**:
  - Pre-compute a set of protected vertices: any vertex incident to an edge with degree $\ne 2$.
  - In `simplify_mesh`, reject candidate collapses if either vertex is protected or if the collapse would merge two distinct boundary loops (Link Condition).

## Risks / Trade-offs

- **[Risk] Seam splitting on multi-component seams creates coincident vertices**:
  - *Mitigation*: Subsequent `weld_vertices` passes must not undo seam splitting. Seam splitting is performed as the final topological phase of `medium` (after `weld_vertices`).
- **[Risk] High island threshold could delete small legitimate features (e.g. screws, small pins)**:
  - *Mitigation*: Default threshold is conservative (4 faces); exposed via CLI flag `--min-island-faces` so users can set it to 0 or higher as needed.
