# Proposal

## Why

3MF files containing assembly components (`<object>` containing `<components><component objectid="..." [transform="..."] /></components>`) or `<build>` items referencing component objects are currently imported as empty meshes (0 vertices, 0 triangles) by `stl23mf`. When an empty mesh enters `--auto-heal` or interactive repair escalation, `MeshHealth::penalty_score()` evaluates to `usize::MAX` (`18446744073709551615`), which causes repeated rollback messages displaying `penalty: 18446744073709551615` across all repair tiers (`light`, `medium`, `max`, `extra`, `simplify`).

## What Changes

- **3MF Component & Transform Resolution**:
  - Support parsing `<components>` and `<component objectid="..." transform="..." />` within `<object>` definitions in `3D/3dmodel.model`.
  - Recursively resolve referenced component objects into triangle meshes.
  - Support 3D affine transformation matrices (`transform` attribute consisting of 12 space-delimited floats `m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32` representing a 4x3 row-major affine transform) for both `<component>` elements and `<build><item>` elements, transforming vertices accordingly.
- **Empty Mesh Escalation Guard**:
  - Guard single-file conversion and batch processing against escalating repair levels or attempting simplification on an empty mesh (`triangles == 0`).
  - If a mesh is empty after loading, report an explicit warning or error and skip repair escalation.
- **Topological Penalty Formatting & Disqualification Safeguard**:
  - Ensure `is_strictly_better` strictly rejects candidates with 0 triangles / `total_edges == 0` so empty meshes can never win tie-breakers.
  - Avoid printing the raw maximum unsigned integer `18446744073709551615` in user-facing CLI messages, formatting it as `infinite` or `disqualified`.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `threemf-import`: Support parsing component-based objects and applying affine coordinate transforms on components and build items.
- `cli-convert`: Prevent repair escalation on empty meshes and format rollback penalty metrics cleanly.
- `mesh-repair`: Disqualify empty meshes (`triangles == 0`) from winning candidate evaluations in `is_strictly_better`.

## Impact

- `src/io/threemf.rs`: Extend XML parsing and mesh assembly to resolve `<components>` and affine transforms.
- `src/repair/diagnostics.rs`: Update `is_strictly_better` to ensure candidates with `total_edges == 0` or empty geometry are strictly disqualified, and provide a user-friendly score string formatter.
- `src/main.rs`, `src/batch.rs`: Skip escalation loop when mesh is empty, and use clean score representations in rollback output.
