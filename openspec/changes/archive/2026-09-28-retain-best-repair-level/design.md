# Design

## Context

During mesh repair escalation (`light` -> `medium` -> `max` -> `extra` -> `simplify`) or explicit `--repair ultra` execution, subsequent passes can sometimes degrade topological health by introducing new non-manifold edges, creating holes, or severely distorting geometry. Currently, escalation mutates the mesh destructively in place without keeping snapshots of earlier superior states.

See `proposal.md` for motivation and `specs/mesh-repair/spec.md` & `specs/cli-convert/spec.md` for requirements.

## Goals / Non-Goals

**Goals:**
- Define a formal topological scoring and candidate comparison function on `MeshHealth`.
- Track the best candidate mesh across escalation passes in `src/main.rs` and `src/batch.rs`.
- Automatically roll back to the best candidate if a higher tier yields an inferior or equal penalty score.
- In `--repair ultra`, cascade through `max` first: retain `max` if watertight, and rollback to `max` if voxel remeshing degrades the result.
- Provide clear user-facing feedback when a rollback occurs.

**Non-Goals:**
- Auto-escalating to `ultra` in default or `--auto-heal` mode (`ultra` remains strictly explicit).
- Modifying the underlying triangulation, stitching, or voxelization algorithms.

## Decisions

### Decision 1: Topological Health Comparison Function
- **Choice**: Implement `penalty_score(&self) -> usize` and `is_better_than(&self, other: &MeshHealth, self_tier: u8, other_tier: u8) -> bool` on `MeshHealth`.
- **Ranking Rules**:
  1. A watertight 2-manifold with triangles > 0 is strictly superior to any non-watertight mesh.
  2. For non-watertight meshes, calculate penalty:
     $$\text{penalty} = (\text{non\_manifold\_edges} \times 2) + \text{open\_edges}$$
     Fewer defects is strictly better.
  3. Tie-breaker: If penalties are equal, the lower repair tier is preferred (e.g., `Light` over `Medium`, `Max` over `Extra`) because it minimizes geometric deviation from the original input.
  4. Empty mesh (`triangles == 0`) is assigned `usize::MAX` penalty.

### Decision 2: Candidate Tracking and Rollback in Escalation Loops
- **Choice**: Encapsulate candidate state during escalation:
  ```rust
  struct RepairCandidate {
      mesh: Mesh,
      health: MeshHealth,
      level_name: String,
      report: RepairReport,
  }
  ```
- **Execution Flow**:
  - Store the initial repair result as `best_candidate`.
  - At each escalation tier (or simplify pass), analyze the newly repaired mesh.
  - If the new result is superior, update `best_candidate`.
  - If the new result is worse or tied, log an explanatory notice (e.g. `"Level 'extra' (score 6) did not improve level 'max' (score 2). Reverting to 'max'."`) and restore `mesh = best_candidate.mesh.clone()`.

### Decision 3: Ultra Protective Cascade
- **Choice**: In `RepairPipeline::apply` for `RepairLevel::Ultra`:
  - Run the `max` repair pipeline first.
  - If `max` results in a watertight manifold (`health.is_watertight`), retain `max` and bypass voxel remeshing entirely.
  - If `max` remains non-manifold, attempt `voxel_remesh(mesh, 256)`.
  - Evaluate the remeshed result; if it has a worse score or zero triangles, rollback to the `max` result.

## Risks / Trade-offs

- **[Risk]** Memory consumption of cloning mesh snapshots.
  - **Mitigation**: A 3D mesh of 100,000 triangles takes ~5 MB of memory. Cloning happens only once per escalation tier, and old inferior snapshots are immediately dropped.
- **[Risk]** Repair report metrics consistency.
  - **Mitigation**: When rolling back, restore `report = best_candidate.report.clone()` so the printed diagnostic metrics match the actual output mesh.
