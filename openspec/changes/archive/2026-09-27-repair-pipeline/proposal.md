# Proposal: Mesh Repair Pipeline and Topological Healing

## Why

Imported STL files and broken 3MF files frequently suffer from disconnected vertices (unindexed triangle soups), degenerate zero-area faces, and inconsistent face normals. To make meshes 3D printable and manifold, `stl23mf` requires an extensible repair engine capable of applying progressive healing passes.

## What Changes

- Introduce a `repair` module defining a modular repair pipeline and reporting diagnostics.
- Implement **Vertex Welding**: merges coincident or near-coincident vertices within a user-configurable epsilon tolerance, updating face indices and eliminating vertex redundancy.
- Implement **Degenerate Face Removal**: identifies and removes triangles with zero area or duplicate vertex indices.
- Implement **Normal Orientation Healing**: traverses adjacent faces to enforce consistent winding order across connected components.
- Enhance CLI with `--repair <none|light>` and `--weld-tolerance <epsilon>` options and output a summary of repairs performed.

## Capabilities

### New Capabilities
- `mesh-repair`: Pipeline for repairing mesh defects including coincident vertex welding, degenerate face removal, and normal consistency.

### Modified Capabilities
- `cli-convert`: Add command-line flags to configure and trigger mesh repair operations during conversion.

## Impact

- Adds `src/repair/` module to the `stl23mf` library.
- Updates `src/main.rs` CLI arguments with `clap`.
- Updates `src/lib.rs` exports.
