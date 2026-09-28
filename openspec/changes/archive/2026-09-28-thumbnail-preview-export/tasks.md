# Tasks

## 1. Dependencies and Module Scaffolding

- [x] 1.1 Add `png` and `open` crates to `Cargo.toml` and verify `cargo check` compiles successfully
- [x] 1.2 Create `src/thumbnail/` module with public API declarations in `src/lib.rs` and verify module imports compile

## 2. Software Rasterizer and Isometric Renderer

- [x] 2.1 Implement AABB bounding box calculation, centering, and isometric camera projection matrix in `src/thumbnail/camera.rs` with unit tests
- [x] 2.2 Implement software Z-buffer and barycentric triangle rasterizer with 3-point lighting and slicer blue/orange color palette in `src/thumbnail/rasterizer.rs` with unit tests
- [x] 2.3 Implement ground plane print bed grid rasterization at `z = min_z` with transparent background in `src/thumbnail/grid.rs`
- [x] 2.4 Implement PNG encoding pipeline generating 512x512 RGBA PNG bytes in `src/thumbnail/render.rs` and verify output image validity with tests

## 3. 3MF Archive Export and Import

- [x] 3.1 Update `src/io/threemf.rs` reader to detect and extract embedded thumbnail bytes from 3MF packages with unit tests
- [x] 3.2 Update `src/io/threemf.rs` writer to embed thumbnail bytes at `Metadata/thumbnail.png`, register relationship in `_rels/.rels`, and declare PNG in `[Content_Types].xml` with unit tests
- [x] 3.3 Update `src/io/mod.rs` (`load_mesh`) to support loading meshes with optional thumbnail extraction

## 4. Terminal Graphics and Desktop Preview

- [x] 4.1 Implement terminal protocol detection (Kitty and iTerm2 inline images) and escape sequence emission in `src/thumbnail/preview.rs`
- [x] 4.2 Implement desktop viewer fallback using temporary file and `open::that()` in `src/thumbnail/preview.rs` with unit tests

## 5. CLI Flags, Prompts and Integration

- [x] 5.1 Add `--preview`, `--regenerate-thumbnail`, and `--no-thumbnail` flags to `Cli` in `src/main.rs`
- [x] 5.2 Implement interactive prompt logic for STL inputs (`[Y/n]` to generate) and 3MF inputs (`[y/N]` to regenerate) in `src/main.rs` and `src/batch.rs`
- [x] 5.3 Implement non-interactive default behaviors for `--non-interactive` and `--auto-heal` preserving existing thumbnails
- [x] 5.4 Add end-to-end integration tests in `tests/` verifying 3MF export with thumbnails, preservation of existing thumbnails, and `--no-thumbnail` flag
