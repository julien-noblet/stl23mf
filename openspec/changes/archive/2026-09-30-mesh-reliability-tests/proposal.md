# Proposal

## Why

Real-world 3D models (from CAD software, 3D scanners, and 3D printing repositories) frequently exhibit malformed structures, dialect variations, extreme topological flaws, and non-conforming packaging. Users occasionally experience parsing failures, panics on out-of-bounds vertex references, infinite loops during hole filling, or rendering division-by-zero crashes on planar geometries. Introducing an exhaustive hardening test suite and defensive edge-case guards is necessary to make `stl23mf` completely crash-proof and rock-solid across all input files.

## What Changes

- **Harden STL I/O**:
  - Make ASCII STL parsing case-insensitive for keywords (`solid`, `facet`, `outer loop`, `vertex`, `endloop`, `endfacet`, `endsolid`).
  - Tolerate scientific notations and variable whitespace/line endings (CRLF/LF).
  - Robust autodetection of binary vs ASCII STL even when the 80-byte header starts with `"solid"` but contains extra padding or trailing metadata.
  - Reject non-finite floating point numbers (`NaN`, `Inf`) and malformed facet declarations.
- **Harden 3MF I/O**:
  - Parse non-self-closing tags such as `<vertex ...></vertex>` and `<triangle ...></triangle>` identically to self-closing variants.
  - Strip XML namespace prefixes (e.g. `<m:vertex>`, `<core:object>`) during XML parsing.
  - Validate triangle vertex indices against actual vertex counts to prevent out-of-bounds panics on corrupt/malicious 3MF files.
  - Tolerate Windows-style backslashes in ZIP paths (`3D\3dmodel.model` and `Metadata\thumbnail.png`).
- **Harden Mesh Repair & Hole Triangulation**:
  - Add iteration and progress guards to ear-clipping hole triangulation to prevent infinite loops on complex/twisted 3D non-planar boundary loops.
  - Prevent division-by-zero and memory blowups in voxel remeshing on zero-thickness (2D planar) or extremely large bounding boxes.
- **Harden Thumbnail Rendering**:
  - Protect camera projection and bounding box fitting against zero-extent or flat 2D geometries (`extent_x == 0` or `extent_y == 0` or `extent_z == 0`).
- **Comprehensive Reliability Test Suite**:
  - Unit, integration, and fuzz-ready regression tests exercising all aforementioned edge cases, corrupt inputs, and stress conditions.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `stl-import`: Adds case-insensitivity, improved binary vs ASCII autodetection with trailing bytes, and float validation (rejecting NaN/Inf).
- `threemf-import`: Adds XML namespace tolerance, non-self-closing tag support, triangle vertex bounds validation, and Windows ZIP path support.
- `mesh-repair`: Adds loop guards against infinite ear-clipping cycles on degenerate hole boundaries, and zero-thickness/extreme bounding box safeguards in voxel remeshing.
- `thumbnail-render`: Adds zero-thickness/coplanar mesh protection against division-by-zero during camera bounding box scaling.

## Impact

- Affected modules: `src/io/stl.rs`, `src/io/threemf.rs`, `src/repair/cleanup.rs`, `src/repair/voxel.rs`, `src/thumbnail/camera.rs`, and integration test suites in `tests/`.
- No breaking CLI changes or API breaks; all valid meshes continue to behave identically, with increased resilience on malformed and non-standard inputs.
