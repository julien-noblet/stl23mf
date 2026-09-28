# Proposal

## Why

The `ultra` repair pipeline uses volumetric Signed Distance Field (SDF) voxelization and Marching Cubes iso-surface reconstruction. While it guarantees a 100% watertight 2-manifold output, it resamples the entire surface, effectively discarding original edge connectivity, sharp CAD facets, and fine surface details.

Because of this inherently destructive nature, `ultra` must never be triggered automatically via `--auto-heal` or prompted in the interactive terminal escalation ladder. Users should only invoke `ultra` through deliberate, explicit command-line selection (`--repair ultra`).

## What Changes

- Remove `ultra` from the interactive escalation ladder (`none` -> `light` -> `medium` -> `max` -> `extra` -> `simplify`). The interactive prompt will stop at `extra` (proposing `--simplify` if non-manifold) and will never propose `ultra`.
- Remove `ultra` from the `--auto-heal` escalation loop. `--auto-heal` will attempt non-destructive and boundary-stitching tiers (`light` -> `medium` -> `max` -> `extra` -> `simplify`) and stop without escalating to `ultra`.
- Retain `--repair ultra` as an explicitly selectable manual repair tier (`stl23mf model.stl --repair ultra`).
- Update CLI help texts, diagnostic warnings, and error messages to inform users that `ultra` is available as a manual destructive fallback when all non-destructive tiers fail.

## Capabilities

### Modified Capabilities
- `cli-convert`: Update `Interactive Manifold Repair Escalation and Automation Flags` to exclude `ultra` from automated and interactive escalation sequences.
- `mesh-repair`: Update `Incremental Pipeline Repair Escalation` to clarify that automated escalation ladders cap at `extra` and `simplify`, while `ultra` remains dedicated to explicit manual invocation.

## Impact

- CLI interface: `--auto-heal` and interactive prompts will no longer unexpectedly replace a model with a volumetric voxel remesh.
- Codebase: `src/main.rs` and `src/batch.rs` escalation loops updated.
- Specs: `cli-convert` and `mesh-repair` requirement specifications updated.
