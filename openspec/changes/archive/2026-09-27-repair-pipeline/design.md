# Design: Mesh Repair Pipeline and Topological Healing

## Context

Input STL files are unindexed triangle soups with duplicated vertices, and 3MF files can contain inverted normals or collapsed faces. This design establishes a modular `repair` module to restore mesh topology and prepare models for slicing.

## Goals / Non-Goals

**Goals:**
- Implement an efficient $O(N)$ vertex welding pass using spatial grid hashing (`(x / eps).floor()` quantization).
- Remove degenerate faces (faces with duplicate vertex indices or zero area).
- Unify face normal orientations across connected components using half-edge / shared-edge adjacency propagation.
- Structure repair passes into a clean pipeline returning a `RepairReport`.
- Expose repair options in the CLI with `--repair <none|light>` and `--weld-tolerance <epsilon>`.

**Non-Goals:**
- Hole filling (closing open boundary loops) and non-manifold edge splitting (Level 2 repair).
- Voxel remeshing or CSG operations (Level 3 repair).

## Decisions

### Decision 1: Spatial Grid Hashing for Vertex Welding
- **Design**: Coordinates are mapped to integer lattice coordinates `(floor(x / eps), floor(y / eps), floor(z / eps))`. A hash map stores existing vertices in each cell and neighbor cells. If an existing vertex is within Euclidean distance $\le \varepsilon$, the new vertex is mapped to that canonical index.
- **Rationale**: Reduces vertex welding time from $O(N^2)$ to $O(N)$ average time, enabling fast processing of multi-hundred-thousand triangle meshes.

### Decision 2: Edge-Based Normal Orientation Propagation
- **Design**:
  - Build an edge-to-face adjacency map using canonical undirected pairs `(min(u, v), max(u, v))`.
  - For each manifold edge shared by two faces, a consistent orientation requires the directed edges to run in opposite directions (`u -> v` on face 1 and `v -> u` on face 2).
  - Use a BFS queue across connected faces: if a neighbor face has conflicting orientation, reverse its winding order (`swap(v2, v3)`).
- **Rationale**: Robust, fast, and does not require building a heavy half-edge data structure for simple non-destructive healing.

### Decision 3: Structured Pipeline and Reporting
- **Design**:
  ```rust
  pub struct RepairReport {
      pub initial_vertices: usize,
      pub final_vertices: usize,
      pub vertices_welded: usize,
      pub initial_triangles: usize,
      pub final_triangles: usize,
      pub degenerate_faces_removed: usize,
      pub normals_flipped: usize,
  }
  ```
- **Rationale**: Provides clear diagnostic feedback to both library callers and CLI users.

## Risks / Trade-offs

- [Non-manifold edges with > 2 faces] → Edges shared by 3 or more faces cannot have a single globally consistent orientation without cutting. Mitigation: BFS skips non-manifold edges during normal propagation and continues across manifold edges.
