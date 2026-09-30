# Tasks

## 1. STL I/O Hardening & Unit Tests

- [x] 1.1 Implement case-insensitive keyword parsing and mixed CRLF/LF line ending support in `read_ascii_stl`, and verify via unit tests in `src/io/stl.rs`.
- [x] 1.2 Harden binary vs ASCII format autodetection to correctly handle binary files starting with `solid` and containing trailing padding, and verify with synthetic test cases in `src/io/stl.rs`.
- [x] 1.3 Add floating-point sanity validation (`is_finite()`) in binary and ASCII STL readers to reject `NaN` and `Infinity` coordinates, and verify with error handling tests.

## 2. 3MF I/O Hardening & Unit Tests

- [x] 2.1 Update `parse_model_xml` and relationship parsing in `src/io/threemf.rs` to use `e.local_name()` to transparently support XML namespace prefixes (e.g. `<m:vertex>`), and verify with test fixtures.
- [x] 2.2 Support non-self-closing tags (`<vertex ...></vertex>` and `<triangle ...></triangle>`) across `Event::Start` and `Event::Empty`, and verify with XML parsing unit tests.
- [x] 2.3 Add explicit bounds checking for triangle vertex indices in `parse_model_xml` to return an explicit error instead of panicking on out-of-bounds indices, and verify with corrupt 3MF tests.
- [x] 2.4 Normalize archive paths to tolerate Windows-style backslashes (`3D\3dmodel.model` and `Metadata\thumbnail.png`), and verify with archive lookup tests.

## 3. Geometric Repair & Algorithm Loop Guards

- [x] 3.1 Implement iteration and progress guards in `triangulate_polygon_ear_clipping` in `src/repair/cleanup.rs` to terminate degenerate or twisted boundary loops gracefully without hanging, and verify with unit tests.
- [x] 3.2 Add zero-extent and flat-mesh guards in `src/repair/voxel.rs` to bypass volumetric remeshing and prevent memory blowups on 2D planes, and verify with flat plane unit tests.

## 4. Software Thumbnail Camera Hardening

- [x] 4.1 Enforce minimum positive extents ($ext \ge 10^{-4}$) in `Camera::new_isometric` in `src/thumbnail/camera.rs` to prevent division by zero or `NaN` scale on flat/coplanar meshes, and verify with unit tests.

## 5. End-to-End Hardening Integration Suite

- [x] 5.1 Create `tests/integration_hardening.rs` containing end-to-end regression tests for all hardened error vectors (corrupt STLs, dialect-heavy 3MFs, flat meshes, degenerate boundary loops), and verify that all integration tests pass with `cargo test`.
