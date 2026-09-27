# Design: Enhanced Mesh Repair & Non-Manifold Defect Healing

## Context

See [proposal.md](proposal.md) for motivation and defect analysis.
`stl23mf` currently applies vertex welding, collapsed-face removal ($v_1=v_2$), coplanar internal sheet removal, and a local 2-manifold BFS for normal unification. When a mesh contains duplicate/overlapping faces, inverted components, and open boundary loops, the BFS cannot traverse non-manifold edges, and normals remain inverted or inconsistent.

## Goals / Non-Goals

**Goals:**

- Eliminate duplicate and opposing back-to-back triangle pairs in $O(N)$ time.
- Correctly orient connected components outward using signed volume for closed shells and extreme vertex normal tests for open shells.
- Detect closed boundary loops of open edges and cap small/moderate planar holes without altering existing vertex coordinates or lowering resolution.
- Ensure all tests are strictly procedural and synthetic; strictly exclude private user STL files (`Jet Pack.stl` or similar).

**Non-Goals:**

- Aggressive lossy vertex merging via large `weld-tolerance` (must only ever be an explicit user override, not a default fix).
- Arbitrary non-manifold surface reconstruction or volumetric voxelization (remeshing).

## Decisions

### 1. Duplicate and Opposing Face Removal (`cleanup.rs`)

**Decision:** Index each triangle by its sorted vertex indices `key = (u1, u2, u3)` where $u1 < u2 < u3$.

- Determine parity/winding relative to canonical sorted order:
  - If a triangle visits $(u1, u2, u3)$ in positive cyclic order, it is `Forward`.
  - If $(u1, u3, u2)$, it is `Reverse`.
- For multiple triangles sharing the same canonical `key`:
  - If two share the same orientation: keep one, discard duplicates.
  - If one is `Forward` and one is `Reverse`: they are opposing back-to-back faces on a zero-thickness surface or internal partition; eliminate both.
- **Alternative considered:** Keeping one opposing face arbitrarily. Discarding both is preferred because back-to-back faces in STL imports almost universally represent phantom internal planes or zero-thickness geometry that creates non-manifold degree-4 edges.

### 2. Global Outward Normal Orientation via Signed Volume (`normals.rs`)

**Decision:**

- Decompose mesh into connected components $C_1, \dots, C_k$ via manifold edges.
- Unify winding locally within each component using BFS traversal.
- For each component $C_i$:
  - Calculate component boundary edge count (degree 1 edges within $C_i$).
  - If $C_i$ has 0 boundary edges (watertight closed shell):
    Compute the signed volume:
    $$V(C_i) = \frac{1}{6} \sum_{(v_1, v_2, v_3) \in C_i} \mathbf{v}_1 \cdot (\mathbf{v}_2 \times \mathbf{v}_3)$$
    If $V(C_i) < 0$, the shell is oriented inward. Swap $v_2$ and $v_3$ for every triangle in $C_i$.
  - If $C_i$ has boundary edges (open shell):
    Find the vertex with the maximum Z coordinate (or maximum on the dominant axis). The triangle incident to this vertex must have its surface normal pointing in the positive Z direction ($N_z > 0$). If $N_z < 0$, invert all triangles in $C_i$.
- **Alternative considered:** Relying only on local edge traversal without global signed volume check. Rejected because an entire shell can be internally consistent yet completely inverted (inside-out).

### 3. Boundary Edge Loop Capping (`cleanup.rs` or `holes.rs`)

**Decision:**

- Collect all open boundary directed edges (edges belonging to exactly 1 triangle: $u \to v$).
- Build adjacency from vertex $v$ to outgoing boundary edge $v \to w$.
- Trace closed boundary loops: $v_1 \to v_2 \to \dots \to v_k \to v_1$.
- If a loop is closed and $3 \le k \le 64$:
  - Triangulate using fan triangulation from loop centroid or ear clipping.
  - Ensure generated triangles traverse boundary edges in reverse direction ($v \to u$) to form 2-manifold degree-2 edges.
- **Alternative considered:** Arbitrary 3D hole filling using Delaunay surfaces. Capping planar/small loops directly is lightweight, deterministic, and avoids bloating or warping the geometry.

### 4. Synthetic Test Strategy (Zero Private Asset Distribution)

**Decision:**

- All tests must be procedural unit and integration tests under `tests/` using generated vertices and triangles:
  - Inverted cube (watertight shell with negative signed volume).
  - Cube with duplicate forward faces and opposing back-to-back faces.
  - Cube with one missing face (boundary loop of 4 vertices to be capped).
- `*.stl` or any other user-supplied files are strictly prohibited from test suites, git commits, or assets.

## Risks / Trade-offs

- **[Risk] High memory consumption on massive meshes (6M+ triangles)**
  $\to$ **Mitigation:** Use flat `Vec` indices and compact `FxHashMap` or sorted vector lookups; avoid creating duplicate mesh copies.
- **[Risk] Complex twisted / non-manifold boundary loops**
  $\to$ **Mitigation:** Only cap simple, non-self-intersecting loops where each vertex appears exactly once in the boundary chain. If a loop is ambiguous or non-simple, leave it uncapped to prevent topological corruption.
