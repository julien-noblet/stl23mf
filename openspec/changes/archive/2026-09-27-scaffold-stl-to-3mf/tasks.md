# Tasks: Scaffold STL to 3MF Conversion Pipeline

## 1. Project Scaffolding & Core Mesh

- [x] 1.1 Initialize Rust project with `Cargo.toml` specifying `stl23mf` library and binary targets with dependencies (`clap`, `zip`, `byteorder`, `quick-xml`) — verify with `cargo check`.
- [x] 1.2 Define core mesh data structures (`Vertex`, `Triangle`, `Mesh`) in `src/mesh/mod.rs` — verify with unit tests for mesh creation and vertex counting.

## 2. STL Reader

- [x] 2.1 Implement binary STL parsing in `src/io/stl.rs` — verify with unit tests parsing synthetic binary STL byte buffers.
- [x] 2.2 Implement ASCII STL parsing and format auto-detection in `src/io/stl.rs` — verify with unit tests parsing ASCII STL content.

## 3. 3MF Packager

- [x] 3.1 Implement 3MF export in `src/io/threemf.rs` creating valid OPC ZIP archives with `[Content_Types].xml`, `_rels/.rels`, and `3D/3dmodel.model` — verify with unit test checking ZIP entries and XML contents.

## 4. CLI & Integration Verification

- [x] 4.1 Implement CLI application in `src/main.rs` integrating reader and writer with `clap` — verify `cargo run -- --help` prints usage information.
- [x] 4.2 Integration test: convert a test STL model to a 3MF archive and verify the generated file contains valid model geometry.
