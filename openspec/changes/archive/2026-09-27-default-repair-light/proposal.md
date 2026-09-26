# Proposal: Enable Light Repair by Default

## Why

Most input STL and 3MF files benefit from baseline topological healing (welding duplicate vertices, removing collapsed triangles, and orienting normals). Setting `light` repair as the default behavior ensures models converted by `stl23mf` are clean and printable out-of-the-box, without requiring users to remember extra flags.

## What Changes

- Change default value of `--repair` in CLI from `none` to `light`.
- Users can still opt-out of repair operations by specifying `--repair none`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `cli-convert`: Update default conversion behavior to run `light` repair unless explicitly disabled.

## Impact

- Modifies `src/main.rs` CLI default argument values and execution flow.
- Updates tests expecting default `none` behavior.
