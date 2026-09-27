# Proposal: PrusaSlicer-Inspired Mesh Simplification & Repair Max

## Why

Some complex 3D meshes (such as high-poly models or scans with topological defects) fail standard light repair or contain excessive triangle densities that overwhelm slicers like PrusaSlicer. Adapting the battle-tested Garland-Heckbert Quadric Edge Collapse decimation pipeline from PrusaSlicer 3.0.0-alpha allows reducing polygon count with controlled geometric error while preserving manifold topology. Introducing a `--repair max` profile provides automated fallback simplification for broken or massive meshes, followed by a light realignment pass.

Because this feature adapts algorithms from PrusaSlicer, this change also updates the project license to GNU AGPL-3.0 and adds proper upstream source attribution.

## What Changes

- **Licensing & Attribution**:
  - Relicense `stl23mf` from MIT/Apache-2.0 to GNU AGPL-3.0 (`AGPL-3.0-or-later`).
  - Add official `LICENSE` file containing GNU AGPL-3.0.
  - Add upstream attribution in headers, `README.md`, and `NOTICE` crediting Prusa Research a.s. (PrusaSlicer 3.0.0-alpha) and Garland & Heckbert (1997).
- **Mesh Simplification Engine (QEM)**:
  - Implement pure Rust Quadric Error Metric (QEM) edge collapse simplification (`src/repair/simplify.rs`).
  - Support detail level presets: `extra-high` (0.001 mm max error, default), `high` (0.01 mm), `medium` (0.1 mm), `low` (0.5 mm), and `extra-low` (1.0 mm).
  - Support decimation ratio percentage (`0%` to `100%`) targeting a specific remaining triangle count.
  - Enforce topological safety guards against face flipping, degenerate triangles, and zero-volume collapses.
- **Repair Max Profile**:
  - Add `RepairLevel::Max` (`--repair max`).
  - Meshes with > 1,000,000 triangles trigger QEM simplification directly.
  - Meshes with <= 1,000,000 triangles run `light` repair first; if residual defects remain, automatic fallback to QEM simplification is triggered.
  - In all simplification cases, a final `light` pass (welding, cleanup, normal unification) is applied to re-mesh and orient facets.
- **CLI Options**:
  - Add `--simplify [PRESET]` (optional preset, defaults to `extra-high`).
  - Add `--decimate <PERCENT>` (decimation percentage).
  - Update `--repair` values to accept `none`, `light`, `max` (default remains `light`).

## Capabilities

### New Capabilities
- `mesh-simplification`: Quadric Error Metric (QEM) edge collapse decimation with detail presets and target decimation percentages, preserving mesh topology and volume.

### Modified Capabilities
- `mesh-repair`: Add `max` repair profile with automatic fallback to simplification, direct simplification trigger for meshes with > 1M faces, and final light realignment pass.
- `cli-convert`: Add `--simplify [PRESET]`, `--decimate <PERCENT>`, and `--repair max` CLI arguments.

## Impact

- **License**: Changed to GNU AGPL-3.0.
- **Dependencies**: No external C++ libraries required; pure Rust implementation using existing standard library and math routines.
- **API**: `RepairLevel::Max` added to `RepairLevel`. New `SimplifyOptions`, `SimplifyPreset`, and `simplify_mesh` added to `stl23mf::repair`.
- **CLI**: New flags `--simplify` and `--decimate`, expanded `--repair` choices.
