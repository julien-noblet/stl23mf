# Research Report: Conditional Mesh Repair (stl23mf)

This research outlines the algorithms and design choices for implementing pre-repair mesh analysis, identifying the 8 defect categories, and orchestrating selective repair.

---

## 1. Algorithm: Pre-Repair Analysis (FR-001, FR-002)

To categorize and count defects, we will analyze the mesh topology and geometry prior to invoking any repair subroutines.

### Defect 1: Naked Edges
*   **Definition**: Edges in the mesh that are adjacent to exactly one triangle.
*   **Detection**: Build an edge map where each undirected edge $(u, v)$ is mapped to its adjacent triangle indices. Count how many edges have exactly 1 adjacent triangle.

### Defect 2 & 3: Planar vs. Non-Planar Holes
*   **Definition**: A boundary loop is a closed cycle of boundary edges (naked edges). A hole is planar if all its vertices lie on a single 3D plane; otherwise, it is non-planar.
*   **Detection**:
    1. Trace boundary cycles from the set of naked edges.
    2. For each cycle, fit a plane using the first three non-collinear vertices (or PCA if needed).
    3. Check if all other vertices in the cycle lie within a tolerance of $1e-4$ from the plane.
    4. If they do, classify the loop as a **Planar Hole**. If not, classify it as a **Non-Planar Hole**.

### Defect 4: Non-Manifold Edges
*   **Definition**: Edges shared by 3 or more triangles.
*   **Detection**: In the edge-to-triangle map, count how many undirected edges $(u, v)$ are associated with $\ge 3$ triangle indices.

### Defect 5: Inverted Normals (Consistent Orientation)
*   **Definition**: Triangles whose orientation is inconsistent with their neighbors.
*   **Detection**:
    1. For every pair of adjacent triangles sharing a manifold edge $(u, v)$, check their vertex ordering.
    2. In a consistently oriented mesh, if triangle 1 lists the edge as $(u, v)$, triangle 2 MUST list it as $(v, u)$.
    3. If they list the edge in the same direction (e.g., both $u \rightarrow v$), then the orientation is inconsistent (inverted normal). We count the number of inconsistent edge crossings.

### Defect 6: Duplicate Faces
*   **Definition**: Separate triangles sharing the exact same three vertex indices (order-independent).
*   **Detection**: Build a hash map keying sorted indices `{u, v, w}` to a list of triangle IDs. If a key has $> 1$ triangle, those are duplicate faces.

### Defect 7: Degenerate Faces
*   **Definition**: Triangles that have zero or near-zero area.
*   **Detection**: Check if any vertex index is duplicated within the triangle (e.g., $u=v$), or if the cross product of the edges is below $1e-12$ (collinear vertices).

### Defect 8: Disjoint Shells
*   **Definition**: Separate connected components of the mesh.
*   **Detection**:
    1. Construct a face adjacency graph where two faces are connected if they share an edge.
    2. Perform a breadth-first search (BFS) or Depth-First Search (DFS) to find the number of connected components (shells).
    3. If components $> 1$, we have disjoint shells.

---

## 2. Research Decisions & Rationale

### Decision: Order of Repair Operations
*   **Choice**: Degenerate/Duplicate Removal $\rightarrow$ Non-Manifold Edge Resolution $\rightarrow$ Hole Filling $\rightarrow$ Inverted Normal Correction $\rightarrow$ Shell Reconciliation.
*   **Rationale**: Degenerate triangles and duplicate faces distort edge adjacency calculations. Fixing them first ensures correct identification of boundary loops and manifold edges. Correcting normals relies on clean manifold topology, so it must follow hole filling and non-manifold resolution.
*   **Alternatives Considered**:
    *   *Repairing sequentially by CLI request*: Rejected because user-defined order can lead to infinite loops or incorrect geometry (e.g. attempting to fill holes before welding vertices will fail to identify the closed loop).

### Decision: Plane-Fitting Tolerance for Planar Holes
*   **Choice**: A distance threshold of $10^{-4}$ units from the plane formed by the first three non-collinear vertices.
*   **Rationale**: STL coordinates are single-precision floats (`f32`). $10^{-4}$ is robust enough to account for floating-point precision issues while correctly isolating non-planar warps.
*   **Alternatives Considered**:
    *   *Linear Regression (PCA)*: Too heavy for simple planar checks.

### Decision: Skipping Repair for Clean Meshes (YAGNI)
*   **Choice**: Immediate early-return of the input mesh if defect counts are 0.
*   **Rationale**: Direct compliance with the YAGNI principle and the spec. Avoids any vertex welding or normal calculations on clean models, optimizing performance.
*   **Alternatives Considered**:
    *   *Always welding vertices by default*: Rejected because it modifies vertex indices of clean models and adds processing overhead.
