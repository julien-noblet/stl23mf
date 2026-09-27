# Proposal: Repair Medium and Seam Splitting

## Why

Complex CAD and 3D scan STL meshes (such as multi-shell parts, thin touching walls, or dirty scans) frequently fail slicer manifold checks even after `max` repair. In particular, the current `max` repair profile automatically triggers lossy QEM mesh simplification when residual defects remain; on meshes with touching shells or non-manifold edges, unconstrained simplification flips facet orientations and tears open edges, exacerbating manifold errors rather than healing them.

Separating geometric repair from decimation and introducing a non-destructive `medium` repair level with island pruning and seam splitting provides watertight, manifold meshes without sacrificing original mesh resolution.

## What Changes

- **Add `medium` Repair Profile (`RepairLevel::Medium`)**: Introduces an intermediate, non-destructive repair level between `light` and `max` that executes local repairs, discards isolated orphan islands, and splits touching seams into independent 2-manifold shells.
- **Isolate Simplification from Repair Profiles**: Remove automatic decimation fallback from repair levels. Decimation will only execute if `--simplify` or `--decimate` is explicitly provided by the user.
- **Default `--simplify` Value**: Ensure `--simplify` without an argument defaults to the `extra-high` preset.
- **Island Pruning**: Detect connected components and purge disconnected orphan facets or micro-islands below a configurable threshold (default: 4 faces).
- **CLI Island Threshold Option**: Add `--min-island-faces <N>` CLI option (default: 4).
- **Seam Splitting**: Detect degree-4 non-manifold edges where two tangent shells meet with balanced winding `(2 fwd, 2 bwd)` and split vertex indices along the seam so both shells become strictly 2-manifold surfaces.
- **Topologically-Safe Simplification**: Enforce boundary and non-manifold vertex locking and Link Condition checks during QEM decimation to prevent seam distortion.

## Non-goals

- Implementing full constructive solid geometry (CSG) volumetric boolean unions of overlapping shells.
- Modifying mesh vertex coordinates during `medium` repair (all geometry remains exact).

## Capabilities

### Modified Capabilities

- `mesh-repair`: Add `RepairLevel::Medium`, island pruning algorithm, seam-splitting algorithm, and decouple automatic simplification from repair levels.
- `cli-convert`: Expose `medium` repair level, `--min-island-faces` flag, and verify `--simplify` defaults to `extra-high`.
- `mesh-simplification`: Enforce topological constraints (locking non-manifold vertices and boundary edges) during decimation.

## Impact

- CLI arguments: `--repair medium` becomes valid; `--min-island-faces` added.
- Internal repair pipeline: `RepairPipeline` adds `RepairLevel::Medium` and island threshold configuration.
- Algorithms: New modules/functions for connected component analysis, orphan island removal, seam splitting, and constrained QEM decimation.
- Backward compatibility: Existing `none`, `light`, and `max` arguments remain valid.
