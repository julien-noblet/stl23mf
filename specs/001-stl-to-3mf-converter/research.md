# Research Report: stl23mf Technical Architecture

This report details the technical decisions and research findings for the `stl23mf` STL-to-3MF converter and repair tool.

## Technical Decisions

### 1. Language: Rust (1.75+)
- **Decision**: Use Rust for the entire application (CLI and Core Library).
- **Rationale**: 
    - **Performance**: Comparable to C++ for geometry processing.
    - **Memory Safety**: Critical for handling untrusted/potentially corrupt user files.
    - **Ecosystem**: High-quality, spec-compliant 3MF and STL libraries.
    - **Cross-platform**: Excellent support for Windows, Linux (x86/ARM), and macOS.

### 2. 3MF Handling: `lib3mf-rs` (specifically `lib3mf-core`)
- **Decision**: Use `lib3mf-rs` for all 3MF operations.
- **Rationale**:
    - **ISO/ASTM 52915 Compliance**: Full support for Core Spec 1.4.0.
    - **Extension Support**: Supports all 9 official extensions (Materials, Production, Slice, Beam Lattice, etc.), which is critical for preserving multicolor, assemblies, and slicer settings.
    - **Validation**: Includes "Strict" and "Paranoid" validation modes to ensure high-quality output.

### 3. STL Handling: `stl_io`
- **Decision**: Use `stl_io` for reading and writing STL files.
- **Rationale**: The industry standard for Rust; fast, safe, and handles both ASCII and Binary formats efficiently.

### 4. Mesh Repair Strategy: Hybrid Engine
- **Decision**: Implement a two-tier repair system.
    - **Tier 1 (Topological)**: Use `mesh_repair` or custom logic for fast "simple" fixes (vertex welding, hole filling, normal normalization).
    - **Tier 2 (Voxel-based)**: Use **Manifold Dual Contouring (MDC)** via the `tessellation` crate for robust repair of severely broken meshes.
- **Rationale**: 
    - MDC matches the quality of Microsoft 3DBuilder's repair logic by ensuring the output is always manifold and watertight.
    - It preserves sharp features (using QEFs) better than Naive Surface Nets or traditional Marching Cubes.

### 5. Memory & Performance
- **Parallelism**: Use `rayon` for data-parallel mesh processing (voxelization, repair) and `tokio` (via `lib3mf-async`) for I/O.
- **Low Memory Mode**: 
    - Implement mesh chunking/streaming for the voxelization phase.
    - Use `mmap` (via `memmap2`) for reading large STL files to keep resident memory low.

## Alternatives Considered

| Technology | Why Rejected |
| :--- | :--- |
| **C++ / lib3mf (Official)** | Complexity of FFI; harder cross-platform management than pure Rust; memory safety risks. |
| **Python / MeshLib** | Latency concerns for very large meshes; deployment complexity (large runtime). |
| **OpenVDB** | Extremely powerful but very heavy dependency for a small CLI tool; `tessellation` provides a lighter, pure-Rust alternative for MDC. |

## Rationale for Hybrid Approach
The user requested "3DBuilder quality." 3DBuilder uses a robust voxelization and remeshing pipeline. While voxelization is computationally expensive and can lose fine detail at low resolutions, it is the only way to "fix" meshes with extreme self-intersections or missing large sections. By attempting topological repair first, we preserve maximum detail for "mostly-good" meshes while falling back to voxels only when necessary.
