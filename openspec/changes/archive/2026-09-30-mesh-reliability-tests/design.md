# Design

## Context

See `proposal.md` for motivation. The codebase is a Rust library and CLI application using `quick_xml` for 3MF XML parsing, `byteorder` for binary STL decoding, and Rayon for multi-core parallelism. The software must run reliably in automated pipelines, slicers, and batch conversions without hanging or panicking.

## Goals / Non-Goals

**Goals:**
- Eliminate all panics (e.g. index-out-of-bounds, unwrap on parse errors) on malformed STL or 3MF inputs.
- Prevent hangs and infinite loops during geometric hole filling and boundary decimation.
- Prevent floating-point anomalies (`NaN`, `Inf`, division by zero) in software thumbnail rendering and volumetric voxelization.
- Add an exhaustive suite of regression and hardening tests covering synthetically corrupt and pathological real-world meshes.

**Non-Goals:**
- Modifying CLI flags, command options, or external output file formats.
- Rewriting core geometric algorithms from scratch; changes are defensive guards, validations, and hardening passes.
- Adding third-party heavyweight external C/C++ dependencies.

## Decisions

### Decision 1: Case-Insensitive & Whitespace-Tolerant ASCII STL Parser
- **Approach**: Convert tokens or line prefixes using `to_ascii_lowercase()` during tokenization. Support both `\n` and `\r\n` line endings natively with `lines()`. Validate that all parsed floats (`f32::is_finite()`) are valid.
- **Alternatives Considered**: Regex-based parsing (rejected due to memory allocation and performance overhead on multi-megabyte ASCII files).

### Decision 2: Local XML Names and Unified Tag Handlers in 3MF
- **Approach**: In `quick_xml`, inspect `e.local_name()` instead of `e.name().as_ref()` to transparently ignore arbitrary XML namespace prefixes (such as `<m:vertex>` or `<core:object>`). Share the vertex and triangle parsing logic between `Event::Start` and `Event::Empty` so non-self-closing tags (`<vertex ...></vertex>`) are parsed identically.
- **Alternatives Considered**: Full XML schema validation with namespace resolution (rejected as too rigid and slow for fast 3MF conversion).

### Decision 3: Explicit Triangle Vertex Bounds Checking
- **Approach**: When parsing `<triangle v1="..." v2="..." v3="...">` in 3MF (and during mesh construction), check that `v1 < vertex_count && v2 < vertex_count && v3 < vertex_count`. Return `Error::ThreeMf(format!("Triangle references out-of-bounds vertex index..."))` if violated.
- **Alternatives Considered**: Clamping indices to `vertex_count - 1` (rejected because it silently corrupts topology and attaches random faces).

### Decision 4: Iteration Budget Guard in Ear-Clipping Hole Triangulation
- **Approach**: In `cleanup.rs`, introduce an iteration counter `max_iterations = remaining_vertices.len() * 4`. In each pass over the polygon vertices, if no valid ear can be clipped after a full cycle, terminate the loop and log a warning rather than looping forever.
- **Alternatives Considered**: Arbitrary unconstrained ear-clipping (the current code, which can hang if all remaining vertices are collinear or non-planar).

### Decision 5: Bounding Box and Zero-Extent Guards
- **Approach**: In `src/thumbnail/camera.rs`, enforce `extent_x.max(1e-4)` and `extent_y.max(1e-4)`. In `src/repair/voxel.rs`, immediately return 0 triangles if `max_extent <= 1e-6` or any bounding dimension is zero, allowing safe rollback to the `max` profile.
- **Alternatives Considered**: Panicking or failing conversion on flat meshes (rejected because 2D planar models or calibration sheets are legitimate 3D printing test files).

### Decision 6: Hardening Test Suite Structure
- **Approach**: Add targeted unit tests in `src/io/stl.rs`, `src/io/threemf.rs`, `src/repair/cleanup.rs`, `src/thumbnail/camera.rs`, plus a dedicated integration test suite `tests/integration_hardening.rs` containing synthetic pathological fixtures.
- **Alternatives Considered**: Storing large binary binary test fixtures in Git (rejected to keep repository size lean; synthetic in-memory fixtures are faster and deterministic).

## Risks / Trade-offs

- **[Risk]** Bounds checking in 3MF parsing adds slight instruction overhead.
  - **Mitigation**: Bounds checks are cheap integer comparisons ($O(1)$) compared to float string parsing.
- **[Risk]** Terminating ear-clipping early leaves open boundary edges.
  - **Mitigation**: An unclosed boundary is correctly detected by `MeshHealth`, triggering clean escalation or rollback rather than freezing the CLI indefinitely.
