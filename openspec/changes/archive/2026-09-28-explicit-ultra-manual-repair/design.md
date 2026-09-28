# Design

## Context

The `stl23mf` repair architecture provides progressive repair tiers: `None` -> `Light` -> `Medium` -> `Max` -> `Extra` -> `Ultra`.
- `Light`: welding, degenerate facet removal, duplicate/opposing face removal, non-manifold internal sheet cleanup, small hole capping, normal orientation.
- `Medium`: orphan island pruning, non-manifold edge decoupling, arbitrary boundary loop decomposition, ear-clipping hole capping.
- `Max`: extended perimeter hole capping.
- `Extra`: adaptive boundary edge stitching across seam gaps and open-shell surface pruning.
- `Ultra`: volumetric reconstruction via narrow-band Signed Distance Field (SDF) voxelization and Marching Cubes 2-manifold extraction.

While `Ultra` guarantees 100% watertight 2-manifold topology, it resamples the mesh into voxels, replacing CAD facets and sharp geometry with an iso-surface.
See `proposal.md - Why` for motivation.

## Goals / Non-Goals

**Goals:**
- Cap the automatic (`--auto-heal`) and interactive prompt escalation sequence at `Extra` (followed by optional `--simplify`).
- Prevent any automatic escalation or terminal prompt suggesting `Ultra`.
- Maintain `--repair ultra` as a fully functional, explicit command-line option for deliberate use.
- Provide clear diagnostic guidance to users when non-destructive tiers fail, explaining that `--repair ultra` is available as a manual fallback.

**Non-Goals:**
- Modifying the internal algorithm of `voxel_remesh` or Marching Cubes.
- Removing `RepairLevel::Ultra` or the ability to escalate programmatically when explicitly called.

## Decisions

1. **Modify `RepairLevel::next_level()`**:
   - `RepairLevel::Extra.next_level()` will return `None` instead of `Some(RepairLevel::Ultra)`.
   - `RepairLevel::Ultra.next_level()` continues to return `None`.
   - *Rationale*: All escalation loops (`main.rs`, `batch.rs`, and any programmatic callers) rely on `next_level()` to query the next tier in the sequence. Making `Extra` the terminal level in `next_level()` ensures consistency across both single-file and batch modes without code duplication.

2. **Update Interactive Escalation Prompts**:
   - In `main.rs` and `batch.rs`, update the simplification prompt message:
     `Repair level 'extra' reached but mesh is still non-manifold (...). Attempt QEM mesh simplification (--simplify extra-high)? [y/N]:`
   - If the mesh remains non-manifold after all non-destructive tiers and simplification, output an informative diagnostic hint:
     `Note: Mesh remains non-manifold. Destructive volumetric reconstruction can be performed explicitly via '--repair ultra'.`

3. **Retain `escalate_to_level(..., RepairLevel::Ultra)`**:
   - Keep `RepairPipeline::escalate_to_ultra` intact so callers who explicitly want to trigger it programmatically can do so.

## Risks / Trade-offs

- **[Risk]** Users running `--auto-heal` on severely broken models (like `Jet Pack.stl`) will not automatically get a watertight model without manual intervention.
  - *Mitigation*: The final summary diagnostic clearly reports residual defects and advises that `--repair ultra` can be run explicitly to obtain a 100% watertight manifold.
