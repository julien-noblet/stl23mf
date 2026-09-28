# Proposal

## Why

During mesh repair escalation (e.g. `light` -> `medium` -> `max` -> `extra` -> `simplify`) or explicit manual `--repair ultra` invocation, aggressive or volumetric stages can sometimes degrade mesh quality—creating new non-manifold edges, distorting geometry, or yielding higher defect counts than earlier tiers.

Currently, escalation mutates the mesh in place without the ability to rollback. When a subsequent level worsens the topology, the degraded result is retained. Introducing an objective topological scoring metric and snapshot rollback ensures the pipeline always preserves the candidate with the best result, preferring lower repair tiers when scores are tied to minimize geometric distortion.

## What Changes

- **Objective Topological Scoring Metric**:
  - Watertight 2-manifold (`is_watertight = true` with `triangles > 0`) is strictly superior to any non-watertight mesh.
  - Non-watertight penalty score: `(non_manifold_edges * 2) + open_edges`. Lower score is better.
  - Tie-breaker: strict preference for the lowest repair level (`Light > Medium > Max > Extra > Ultra`) to preserve original geometry and features.
  - Empty mesh guard: `triangles == 0` is disqualified (infinite penalty).
- **Escalation Best Candidate Retention & Rollback**:
  - In single-file conversion and batch directory mode, track the best mesh snapshot during repair escalation (`light` -> `medium` -> `max` -> `extra` -> `simplify`).
  - If a subsequent level produces a higher (worse) defect score, automatically revert to the best prior candidate.
  - Provide clear console messaging when a higher level is rolled back to a better lower level.
- **Protective Cascade for `--repair ultra`**:
  - When `--repair ultra` is explicitly invoked, first apply standard `max` repair.
  - If `max` achieves a watertight 2-manifold, retain `max` and bypass destructive voxel remeshing.
  - If `max` is non-manifold, attempt `ultra` voxel reconstruction.
  - If `ultra` yields worse topology or fails compared to `max`, automatically revert to `max`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `mesh-repair`: Introduce topological scoring comparison and rollback mechanism to retain the best candidate across repair passes, with `--repair ultra` cascading through `max` before voxel remeshing.
- `cli-convert`: Update interactive and automated repair escalation in single-file and batch mode to rollback to the best candidate and notify the user when a level regression is prevented.

## Impact

- **Core Library (`src/repair/`)**: Extend `MeshHealth` with score comparison methods, implement candidate snapshotting in `RepairPipeline`.
- **CLI & Batch Pipeline (`src/main.rs`, `src/batch.rs`)**: Update escalation loops to track best candidate mesh, report rollbacks, and write the optimal mesh.
