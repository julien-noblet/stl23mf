# Proposal: Manifold Repair Escalation and Diagnostics

## Why

When converting STL or 3MF files, meshes may remain non-manifold (containing open boundary edges, degree >= 3 non-manifold edges, or disconnected components) after the initial repair pass. Currently, `stl23mf` produces the output file without alerting the user to remaining topological defects or offering higher repair tiers. Users need interactive repair escalation, non-interactive flags (`--auto-heal` and `--non-interactive`), granular progress tracing via multi-level verbosity (`-v`, `-vv`, `-vvv`), and a guaranteed final mesh manifold status report.

## What Changes

- **Manifoldness Check and Repair Escalation**:
  - Automatically evaluate whether a mesh is a watertight 2-manifold (degree 2 for all edges, consistent orientation) after repair.
  - If non-manifold in interactive mode, prompt the user to incrementally escalate the repair level (`none` -> `light` -> `medium` -> `max`).
  - When `max` repair is reached and the mesh is still non-manifold, prompt to apply QEM polygon simplification (`--simplify`).
  - Apply escalation incrementally on the already processed in-memory mesh to avoid redundant computations.
- **Automation CLI Flags**:
  - Add `--auto-heal`: automatically escalates repair levels up through `max` and `simplify` without interactive prompting whenever residual non-manifold defects are detected.
  - Add `--non-interactive`: disables interactive prompts and exits at the requested repair level without escalation.
- **Progress Tracing & Diagnostics Verbosity**:
  - Multi-level verbosity flags (`-v`, `-vv`, `-vvv`) using count action to log real-time processing progress, algorithmic heuristics, and detailed geometry/topology statistics.
- **Final Mesh Status Reporting**:
  - In all conversion paths (interactive, `--auto-heal`, `--non-interactive`, and batch), output a final topological status indicating whether the mesh is a watertight 2-manifold or detailing residual defects (open edges, non-manifold edges).

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `cli-convert`: Add `--auto-heal`, `--non-interactive`, `-v`/`-vv`/`-vvv` verbosity flags, interactive repair escalation prompt on non-manifold meshes, and final manifold status reporting.
- `mesh-repair`: Expose comprehensive manifold diagnostics (open boundary edges, non-manifold edges, watertightness) and incremental repair escalation pipelines.

## Impact

- CLI parsing in `src/main.rs` and batch processor in `src/batch.rs`.
- Repair module in `src/repair/mod.rs` and `src/repair/cleanup.rs` to provide structured topology health metrics and incremental escalation support.
- User experience: interactive prompts for non-manifold meshes by default in TTY environments, with seamless automation via `--auto-heal` or `--non-interactive`.
