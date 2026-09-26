# Design: Scaffold STL to 3MF Conversion Pipeline

## Context

Greenfield project aimed at converting 3D STL files to 3MF archives. See `proposal.md` for background motivation.

## Goals / Non-Goals

**Goals:**
- Provide a clean Rust workspace structured with `lib.rs` (core operations) and `main.rs` (CLI).
- Define simple, efficient in-memory mesh representations (`Mesh` with vertices and indexed triangle faces).
- Support binary and ASCII STL parsing with auto-detection.
- Produce compliant 3MF zip archives with valid OPC packaging and model XML.
- Provide a clean CLI interface using `clap`.

**Non-Goals:**
- Advanced mesh repair algorithms (welding, normal re-orientation, hole-filling) are deferred to subsequent changes.
- Complex 3MF extensions (production, color, slice extensions) are out of scope for this baseline.
- 3MF reader / import is deferred to a follow-up change.

## Decisions

### Decision 1: Dual Crate Structure (`lib.rs` + `main.rs`)
- **Rationale**: Keeps all parsing, mesh processing, and export logic decoupled from CLI concerns, making future web service or WASM targets straightforward to implement.
- **Alternative considered**: Single binary-only crate (rejected: harder to reuse and unit test).

### Decision 2: In-Memory Mesh Structure
- **Design**:
  ```rust
  pub struct Vertex {
      pub x: f32,
      pub y: f32,
      pub z: f32,
  }

  pub struct Triangle {
      pub v1: u32,
      pub v2: u32,
      pub v3: u32,
  }

  pub struct Mesh {
      pub vertices: Vec<Vertex>,
      pub triangles: Vec<Triangle>,
  }
  ```
- **Rationale**: An indexed representation directly maps to 3MF's `<vertices>` and `<triangles>` elements. While STL files are soup-of-triangles (unindexed), initial import can either append vertices directly or perform lightweight deduplication.

### Decision 3: 3MF Packaging via `zip` and XML Templating
- **Design**: Use the `zip` crate to construct the OPC archive:
  - `[Content_Types].xml` (specifying XML and 3dmodel content types)
  - `_rels/.rels` (specifying root relationship to `/3D/3dmodel.model`)
  - `3D/3dmodel.model` (the 3D model XML document)
- **Rationale**: 3MF is an Open Packaging Conventions container. Generating well-structured XML into standard ZIP files ensures compatibility with PrusaSlicer, Bambu Studio, and other standard 3MF viewers.

## Risks / Trade-offs

- [Memory usage on huge STL files] → Streaming vertices into memory before writing 3MF. Acceptable for typical 3D printing models (< a few million faces).
- [Ambiguous STL ASCII vs Binary] → STL files starting with `solid` can sometimes be binary files with that prefix in the 80-byte header. Mitigation: inspect header, file length against expected `84 + 50 * N` formula.
