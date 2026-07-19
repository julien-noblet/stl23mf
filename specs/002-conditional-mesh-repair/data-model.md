# Data Model: Conditional Mesh Repair (stl23mf)

This document describes the key data structures representing mesh diagnostics and repair configurations for the selective repair system.

---

## 1. Data Structures

### `DefectInventory` (Struct)
Represents the exact counts of detected issues across the 8 error categories.

*   **Fields**:
    *   `naked_edges`: `usize` (Number of open/boundary edges)
    *   `planar_holes`: `usize` (Number of planar boundary loops)
    *   `non_planar_holes`: `usize` (Number of non-planar boundary loops)
    *   `non_manifold_edges`: `usize` (Number of edges shared by $> 2$ faces)
    *   `inverted_normals`: `usize` (Number of inconsistent normal orientation boundaries)
    *   `duplicate_faces`: `usize` (Number of redundant triangles)
    *   `degenerate_faces`: `usize` (Number of zero-area or collapsed triangles)
    *   `disjoint_shells`: `usize` (Number of separate components in the mesh; a manifold has 1 shell, so disjoint shells is defined as $\max(0, \text{total\_shells} - 1)$)

*   **Methods**:
    *   `is_defect_free() -> bool`: Returns `true` if all defect counts are exactly 0.
    *   `total_defects() -> usize`: Sum of all defect counts.

---

### `MeshAnalysis` (Struct)
Combines the diagnostics and basic mesh properties.

*   **Fields**:
    *   `defects`: `DefectInventory`
    *   `vertex_count`: `usize`
    *   `triangle_count`: `usize`

---

### `RepairConfig` (Struct)
Defines which specific errors are permitted to be repaired.

*   **Fields**:
    *   `repair_naked_edges`: `bool`
    *   `repair_planar_holes`: `bool`
    *   `repair_non_planar_holes`: `bool`
    *   `repair_non_manifold_edges`: `bool`
    *   `repair_inverted_normals`: `bool`
    *   `repair_duplicate_faces`: `bool`
    *   `repair_degenerate_faces`: `bool`
    *   `repair_disjoint_shells`: `bool`
    *   `voxel_fallback_allowed`: `bool`

---

## 2. Validation Rules & State Transitions

### Mesh Validation Logic
A mesh transitions through the following analysis states during its lifetime:

```mermaid
graph TD
    A[Unchecked Mesh] -->|Analyze Topology| B(MeshAnalysis Created)
    B -->|defects == 0| C[Direct Output / Skip Repair]
    B -->|defects > 0| D[Filter RepairConfig]
    D -->|Perform Selective Repair| E[Repaired Mesh]
    E -->|Re-Analyze Topology| F{Validation Pass}
    F -->|Remaining Defects == 0| G[Output Repaired Mesh]
    F -->|Remaining Defects > 0| H[Log Fatal Error & Exit with Failure / No Output File]
```

1.  **Duplicate/Degenerate Check**: Evaluated first. If degenerate faces are present, they are removed, causing the mesh to transition to a modified vertex/triangle state.
2.  **Manifold Check**: Boundary edge detection and manifold checks are re-evaluated after degenerate removal.
3.  **Post-Repair Validation**: The post-repair analysis report must verify that the targeted elements in the `DefectInventory` have been reduced to 0. If any targeted defects remain unresolved, the system logs a fatal error, discards output, and exits with a non-zero exit code.
