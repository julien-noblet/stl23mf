# Design

## Context

See [proposal.md](proposal.md) for the problem statement and motivation.

`stl23mf` processes 3D meshes through `RepairPipeline` in [src/repair/mod.rs](../../src/repair/mod.rs). Currently, simplification is only implemented via Quadric Error Metrics (QEM) edge collapse in [src/repair/simplify.rs](../../src/repair/simplify.rs). In the existing pipeline, simplification runs late: `apply_medium_pass` or `apply_extra_pass` is performed first, which cuts tangent seams, decouples non-manifold edges, and runs expensive ear-clipping hole capping on full-resolution geometry. Furthermore, when `--progress` is enabled, [src/main.rs](../../src/main.rs) skips `print_repair_report` and suppresses triangle reduction feedback.

## Goals / Non-Goals

**Goals:**
- Provide a dedicated planar decimation algorithm that detects coplanar triangle clusters and replaces dense internal tessellation with a minimal 2D triangulation.
- Strictly freeze all cluster boundary edges, non-coplanar feature edges, holes, and silhouette edges: zero vertex displacement and zero edge collapse along boundaries.
- Re-order the pipeline so that planar decimation runs early (immediately after vertex welding and degenerate face removal), drastically reducing triangle counts before heavy topological repair passes.
- Expose the capability via `--simplify-planar` with a configurable normal angular deviation threshold `--planar-angle <DEGREES>` (defaulting to `0.5°`).
- Ensure decimation metrics and initial/final triangle counts are reported even when `--progress` is active.

**Non-Goals:**
- Replacing QEM edge collapse: QEM remains available for organic and general decimation via `--simplify [PRESET]` and `--decimate <PERCENT>`.
- Decimating curved surfaces: Non-coplanar facets (whose normal deviation exceeds `--planar-angle`) are completely skipped.

## Decisions

### Decision 1: Planar Decimation via Region Clustering and 2D Ear Clipping vs. Constrained QEM

- **Chosen Approach**: Cluster adjacent coplanar faces, extract the immutable boundary loop(s), remove all interior vertices/faces, and retriangulate the planar region in 2D using ear clipping on the projected plane.
- **Rationale**: QEM edge collapse inherently contracts edges towards an optimal position, which requires complex locking logic to avoid shifting boundary vertices or rounding corners. In contrast, polygon retriangulation completely removes internal vertices while leaving boundary vertices at their exact coordinates.
- **Alternatives Considered**:
  - *Constrained QEM with infinite boundary cost*: Computationally heavier and prone to stalling on planar grids with locked boundaries without achieving optimal minimal triangulation.

### Decision 2: Early Pipeline Ordering in `RepairPipeline`

- **Chosen Approach**:
  1. *Step 1: Minimal topology prep* — `weld_vertices` + `remove_degenerate_faces` + `compact_vertices`.
  2. *Step 2: Early Simplification* — Run `simplify_planar_mesh` (if `--simplify-planar` requested) and/or `simplify_mesh` (if QEM requested).
  3. *Step 3: Repair tier execution* — Run `apply_light_pass`, `apply_medium_pass`, or `apply_extra_pass` directly on the decimated mesh.
- **Rationale**: Tessellated CAD planes with hundreds of thousands of triangles cause excessive memory allocation and execution time in downstream hole capping and seam splitting. Decimating first allows subsequent stages to run up to 10x faster.
- **Alternatives Considered**:
  - *Post-repair simplification*: The current approach, which leaves seams and boundary edges locked, severely limiting decimation efficacy and slowing down execution.

### Decision 3: CLI Flags and Parameter Mapping

- **Chosen Approach**: Add `pub simplify_planar: bool` and `pub planar_angle: f32` (default `0.5`) in [src/cli.rs](../../src/cli.rs). Forward them via `RepairPipeline::with_planar_options(enabled: bool, angle_tolerance: f32)`.
- **Rationale**: Keeps coplanar decimation independent of QEM presets, allowing users to combine planar decimation with repair levels or specific decimation options without ambiguous CLI overloading.

### Decision 4: Output and Progress Reporting

- **Chosen Approach**: Add `triangles_planar_simplified: usize` to `RepairReport`. In [src/main.rs](../../src/main.rs), print simplification metrics via `progress.println(...)` so that output is displayed above the interactive progress bar rather than being suppressed.
- **Rationale**: Users need immediate confirmation that simplification has executed and see the exact triangle count reduction.

## Risks / Trade-offs

- **[Risk] Complex non-convex planar regions or planar regions with internal holes**
  → *Mitigation*: Leverage the robust boundary loop decomposition and 2D ear clipping triangulation algorithm already implemented in `src/repair/cleanup.rs` (`cap_boundary_holes_advanced` / `decompose_boundary_loops`), projecting 3D vertices onto the cluster's best-fit 2D coordinate plane.
- **[Risk] Slight normal noise in CAD exports causing planar surfaces to fragment**
  → *Mitigation*: The `--planar-angle` threshold (default 0.5°, adjustable via CLI) accommodates minor normal floating-point deviations while maintaining geometric fidelity.
