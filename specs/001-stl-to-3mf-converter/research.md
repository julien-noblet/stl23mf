# Research: stl23mf (STL to 3MF Converter & Repair)

## Phase 0: Findings

### Decision 1: Geometry & Repair Engine
- **Choice**: `baby_shark` + Custom Manifold Dual Contouring (MDC)
- **Rationale**: `baby_shark` provides robust pure-Rust geometry primitives and voxel remeshing. MDC is the preferred algorithm for "3DBuilder-level" repair as it preserves sharp features while ensuring manifoldness.
- **Alternatives considered**: `MeshLib` (C++ wrapper, complex build), `mesh-repair` (explicit only, limited for extreme issues).

### Decision 2: 3MF Standard Compliance
- **Choice**: `lib3mf` (Rust crate)
- **Rationale**: `lib3mf` is a pure Rust implementation for parsing and writing 3MF files. It supports core geometry and is extensible for multicolor/materials.
- **Compliance**: Will target ISO/IEC 25422:2025 (latest 3MF standard). Note: ISO/ASTM 52915 is AMF; the project will focus on 3MF as per user request.

### Decision 3: Large File Handling (1GB - 10GB)
- **Choice**: `memmap2` + `stl_io` (IndexedMesh)
- **Rationale**: Memory mapping allows the OS to handle paging for massive STL files, preventing OOM errors on limited devices (like Raspberry Pi with `--low-memory`). `stl_io` supports streaming reading.
- **Alternatives considered**: Full buffered read (rejected due to 10GB scale).

### Decision 4: Parallelism & Performance
- **Choice**: `rayon`
- **Rationale**: `rayon` is the standard for data-parallelism in Rust. It will be used for both multi-file batch processing and internal mesh operations (e.g., parallel voxelization).

### Decision 5: CLI & Packaging
- **Choice**: `clap` (v4) + `cargo-dist`
- **Rationale**: `clap` provides a robust, type-safe CLI interface with support for progress bars and complex flagging. `cargo-dist` simplifies multi-platform distribution.

## Technical Clarifications
- **Voxel Resolution**: Default to dynamic resolution based on bounding box and target error margin, but allow manual override via `--resolution`.
- **Hybrid Repair Flow**: 1. Topological repair (fast). 2. Manifold check. 3. If still non-manifold or "paranoid mode" set -> Voxel remeshing (thorough).
