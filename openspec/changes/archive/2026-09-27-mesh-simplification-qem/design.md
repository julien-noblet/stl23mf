# Technical Design: QEM Mesh Simplification & Repair Max

## Context

The current `stl23mf` mesh repair engine (`src/repair/`) provides vertex welding, degenerate face removal, duplicate/opposing face removal, non-manifold internal sheet pruning, hole loop capping, and normal orientation unification. 

Certain dense meshes or organic scans contain micro-defects or excessive polygon counts that cause slicers to struggle. PrusaSlicer (3.0.0-alpha) implements a fast, robust simplification algorithm based on Garland & Heckbert's Quadric Error Metrics (QEM) edge collapse (`src/slic3r-biz-algorithms/src/Slic3r/Biz/Algorithms/QuadricEdgeCollapse.cpp` and `src/slic3r-shared/src/Slic3r/App/Plater/SimplifyGizmo.cpp`).

Because this implementation adapts algorithms and presets directly from PrusaSlicer, the codebase is relicensed under the GNU Affero General Public License v3.0 (AGPL-3.0) with upstream attribution.

## Goals / Non-Goals

**Goals:**
- Provide a pure Rust implementation of Garland-Heckbert Quadric Edge Collapse in `src/repair/simplify.rs`.
- Implement PrusaSlicer detail level presets:
  - `extra-high`: `0.001` mm (default)
  - `high`: `0.01` mm
  - `medium`: `0.1` mm
  - `low`: `0.5` mm
  - `extra-low`: `1.0` mm
- Implement decimation targeting: $\text{target\_triangles} = \text{round}(\text{initial\_triangles} \times (100 - \text{pct}) / 100)$.
- Enforce topological validity during collapses (normal flip prevention with dot product threshold, prevention of duplicate vertex indices in triangles).
- Implement `--repair max`:
  - If initial triangle count > 1,000,000: directly trigger QEM simplification (`extra-high` preset).
  - If initial triangle count <= 1,000,000: run `light` pass first. If residual defects remain (open edges, unhealed non-manifold elements), fallback to QEM simplification.
  - In all cases where simplification occurs, execute a final `light` pass (welding, cleanup, normal unification) on the resulting mesh.
- Update `Cargo.toml`, `LICENSE`, `README.md`, and code headers to AGPL-3.0 with attribution.

**Non-Goals:**
- Interactive GUI / slider interfaces.
- Texture coordinate (UV) or vertex color preservation during edge collapse (stl23mf handles geometry).
- External C++ dependencies or bindings to libslic3r/CGAL.

## Decisions

### 1. Pure Rust QEM Implementation
- **Rationale**: Implementing QEM directly in Rust ensures zero C/C++ build dependencies, easy compilation via `cargo build`, cross-platform portability, and safety.
- **Data structures**:
  - `SymMat`: 10-element array of `f64` representing the upper triangular elements of the $4 \times 4$ plane quadric matrix:
    $$[m_0, m_1, m_2, m_3, m_4, m_5, m_6, m_7, m_8, m_9]$$
  - Face quadrics: For plane $ax + by + cz + d = 0$, $Q = p \cdot p^T$.
  - Vertex quadrics: $Q_v = \sum_{f \in F(v)} Q_f$.
  - Candidate evaluation: For edge $(u, v)$, evaluate $Q = Q_u + Q_v$. Solve for optimal position $\bar{v} = Q^{-1} \begin{bmatrix} 0 & 0 & 0 & 1 \end{bmatrix}^T$ via Cramer's rule / $3 \times 3$ determinant. If singular or determinant $\approx 0$, fallback to $\min(v_u, v_v, (v_u + v_v)/2)$.
  - Candidate queue: Use `std::collections::BinaryHeap` with lazy deletion (tracking vertex modification epochs or timestamps) to dynamically update edge collapse costs.

### 2. Topological Verification & Normal Flipping Protection
- **Rationale**: Adapting PrusaSlicer's `is_flipped` logic prevents surface fold-overs and inverted triangles:
  - For each triangle incident to vertex $u$ or $v$ that would be modified, check $\vec{n}_{new} \cdot \vec{n}_{old} \ge 0.2$ (approx 80 degrees max deflection).
  - Check that candidate collapse does not degenerate non-incident triangles.

### 3. Repair Max Decision Flow & Defect Detection
- **Detection of residual defects**:
  - After the initial `light` pass, inspect edge connectivity: if open boundary edges (degree 1) or non-manifold edges (degree $\ge 3$) remain, the mesh is considered unhealed.
  - If defects remain or triangle count > 1,000,000, trigger simplification with preset `extra-high` (or user-specified decimation ratio).
  - Always finish with a light pass (weld coincident vertices, purge any degenerates, unify normals).

### 4. CLI Argument Design
- `--repair <none|light|max>`: Enum string parsed into `RepairLevel::{None, Light, Max}`.
- `--simplify [PRESET]`: Clap argument with `default_missing_value = "extra-high"` and `num_args = 0..=1`.
- `--decimate <PERCENT>`: `f32` between 0.0 and 100.0.

### 5. Licensing and Attribution
- Relicense to `AGPL-3.0-or-later`.
- Create `LICENSE` file containing GNU AGPL-3.0.
- Create `NOTICE` file citing Prusa Research a.s., PrusaSlicer 3.0.0-alpha, Garland & Heckbert (1997), and Sven Forstmann.

## Risks / Trade-offs

- **[Risk] High memory or slow execution on large meshes (>1M triangles)**
  - *Mitigation*: Pre-allocate vertex and edge adjacency buffers; use efficient flat vectors instead of nested pointer structures.
- **[Risk] User model privacy (`Jet Pack.stl`)**
  - *Mitigation*: Strictly never commit, track, or reference `Jet Pack.stl` in tests. All automated tests use procedurally generated meshes (spheres, boxes, pyramids, cylinders).
- **[Risk] Over-simplification distorting fine features**
  - *Mitigation*: `extra-high` preset uses a strict error threshold ($10^{-3}$ mm = 1 micron), preserving sub-millimeter precision.
