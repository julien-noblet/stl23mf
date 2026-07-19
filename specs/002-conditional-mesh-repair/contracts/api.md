# Interface Contracts: Conditional Mesh Repair (stl23mf)

This document defines the public interface contracts for both the core geometry library `libstl23mf` and the command-line interface `stl23mf`.

---

## 1. Core Library API Contract (libstl23mf)

The library exposes the analysis and selective repair API to consumer crates.

```rust
pub mod models {
    pub mod mesh {
        pub struct Mesh {
            pub vertices: Vec<Vertex>,
            pub triangles: Vec<Triangle>,
        }
    }
}

pub mod diagnostics {
    use super::models::mesh::Mesh;

    #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
    pub struct DefectInventory {
        pub naked_edges: usize,
        pub planar_holes: usize,
        pub non_planar_holes: usize,
        pub non_manifold_edges: usize,
        pub inverted_normals: usize,
        pub duplicate_faces: usize,
        pub degenerate_faces: usize,
        pub disjoint_shells: usize,
    }

    impl DefectInventory {
        pub fn is_defect_free(&self) -> bool;
        pub fn total_defects(&self) -> usize;
    }

    pub struct MeshAnalysis {
        pub defects: DefectInventory,
        pub vertex_count: usize,
        pub triangle_count: usize,
    }

    /// Performs topology checks on the mesh to build a diagnostic inventory.
    pub fn analyze_mesh(mesh: &Mesh) -> MeshAnalysis;
}

pub mod repair {
    use super::models::mesh::Mesh;
    use super::diagnostics::DefectInventory;
    use crate::error::Result;

    #[derive(Debug, Clone)]
    pub struct RepairConfig {
        pub repair_naked_edges: bool,
        pub repair_planar_holes: bool,
        pub repair_non_planar_holes: bool,
        pub repair_non_manifold_edges: bool,
        pub repair_inverted_normals: bool,
        pub repair_duplicate_faces: bool,
        pub repair_degenerate_faces: bool,
        pub repair_disjoint_shells: bool,
        pub voxel_fallback_allowed: bool,
    }

    impl Default for RepairConfig {
        fn default() -> Self; // All fields true
    }

    /// Orchestrates selective repair based on the provided configuration.
    pub fn repair_selective(mesh: Mesh, config: &RepairConfig) -> Result<Mesh>;
}
```

---

## 2. Command-Line Interface (CLI) Schema Contract

The command-line interface `stl23mf` exposes these options to control conditional checks and selective repairs.

### Arguments & Flags
*   **Positional Input**: `[input]` (The path to the source STL or 3MF file or directory).
*   **`--input` (named)**: `--input <PATH>` (Explicit named input path. Mutual exclusion: error if both positional and `--input` are present).
*   **`--repair-only`**: `--repair-only <ERRORS>` (A comma-separated list of errors to correct. Supported values: `naked-edges`, `planar-holes`, `non-planar-holes`, `non-manifold-edges`, `inverted-normals`, `duplicate-faces`, `degenerate-faces`, `disjoint-shells`. Default: all).

### CLI Output Schema (JSON Log Format)
When `--log-format json` is enabled, the diagnostic phase must produce a structured output:

```json
{
  "level": "INFO",
  "timestamp": "2026-07-19T10:24:00Z",
  "event": "mesh_analysis",
  "data": {
    "file": "input.stl",
    "vertex_count": 8,
    "triangle_count": 10,
    "defects": {
      "naked_edges": 16,
      "planar_holes": 4,
      "non_planar_holes": 0,
      "non_manifold_edges": 0,
      "inverted_normals": 0,
      "duplicate_faces": 0,
      "degenerate_faces": 0,
      "disjoint_shells": 0
    }
  }
}
```

If the mesh has 0 defects, the repair skip event is logged:
```json
{
  "level": "INFO",
  "timestamp": "2026-07-19T10:24:01Z",
  "event": "repair_skipped",
  "data": {
    "file": "input.stl",
    "reason": "defect_free"
  }
}
```

### CLI Exit Codes
*   `0`: Success (mesh repaired successfully, or clean mesh bypassed repair).
*   `1`: General failure (filesystem error, invalid path).
*   `2`: Invalid CLI arguments (e.g. invalid error type passed to `--repair-only`).
*   `3`: Dependent defect conflict (requested repair is blocked by unselected upstream defect).
*   `4`: Repair validation failure (targeted defects remained after repair pipeline ran).

### CLI Error & Warning Scenarios (JSON Log Format)

#### 1. Invalid argument passed to `--repair-only` (Exit Code 2)
```json
{
  "level": "FATAL",
  "timestamp": "2026-07-19T10:24:02Z",
  "event": "invalid_argument",
  "message": "Unrecognized repair type 'typo-error'. Supported types: naked-edges, planar-holes, non-planar-holes, non-manifold-edges, inverted-normals, duplicate-faces, degenerate-faces, disjoint-shells."
}
```

#### 2. Dependent defect blocked (Exit Code 3)
```json
{
  "level": "FATAL",
  "timestamp": "2026-07-19T10:24:03Z",
  "event": "dependent_defect_blocked",
  "message": "Repair 'planar-holes' is topologically blocked by detected 'degenerate-faces' which is not selected for repair."
}
```

#### 3. Post-repair validation fails (Exit Code 4)
```json
{
  "level": "FATAL",
  "timestamp": "2026-07-19T10:24:04Z",
  "event": "repair_validation_failed",
  "message": "Mesh repair validation failed: 4 planar-holes remained uncorrected. Output file was not written."
}
```

#### 4. Global voxel remeshing warning during selective repair
```json
{
  "level": "WARN",
  "timestamp": "2026-07-19T10:24:05Z",
  "event": "global_voxel_fallback",
  "message": "Topological repair failed for 'planar-holes'. Falling back to global voxel remeshing, which has repaired all defects non-selectively."
}
```

