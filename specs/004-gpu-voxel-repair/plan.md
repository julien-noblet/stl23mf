# Implementation Plan: GPU-Accelerated Voxel Repair

**Branch**: `004-gpu-voxel-repair` | **Date**: 2026-07-19 | **Spec**: [spec.md](file:///home/julien/projects/stl23mf/specs/004-gpu-voxel-repair/spec.md)

**Input**: Feature specification from `/specs/004-gpu-voxel-repair/spec.md`

## Summary

The goal is to implement GPU-accelerated voxel remeshing to speed up mesh repair for large STL files. We will introduce a `--gpu` CLI option and expose the option in the library's `RepairConfig`. The system will detect GPU availability at runtime, targeting the CUDA runtime (primary) and Vulkan/WebGPU via `wgpu` (cross-platform alternative). If no compatible GPU is available, the tool falls back to the CPU with a warning. VRAM Out-of-Memory (OOM) errors will trigger immediate, clean termination.

## Technical Context

**Language/Version**: Rust 1.75+

**Primary Dependencies**:
- `clap` (CLI parsing)
- `wgpu` (cross-platform WebGPU/Vulkan backend)
- `cudarc` (CUDA runtime management and PTX loading)
- `baby_shark` (CPU voxel fallback)
- `log` / `env_logger` (logging and warnings)

**Storage**: N/A (in-memory mesh representation; optional temp file chunking inherited from CPU fallback)

**Testing**: `cargo test` with mocked GPU contexts, unit tests for parameter propagation, CLI integration tests

**Target Platform**: Linux (x86_64, Nvidia GPU with proprietary driver and CUDA toolkit or Vulkan drivers)

**Project Type**: Library & CLI

**Performance Goals**: GPU voxelization phase must complete at least 30% faster than CPU execution for meshes >500k triangles.

**Constraints**:
- GPU Out-of-Memory (VRAM) must terminate execution immediately and cleanly with a VRAM OOM error message on `stderr`.
- Output on TTY/non-TTY must follow standard logging format and progress bar logic.

**Scale/Scope**: Local processing tool; GPU VRAM limit is the primary bottleneck.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

1. **Library-First Development**:
   - **Requirement**: Standalone, modular library logic.
   - **Compliance**: All GPU checking and execution logic resides in `src/lib/repair/gpu.rs` and is exposed via `RepairConfig` in the `stl23mf` library.
2. **CLI-First Interface**:
   - **Requirement**: CLI standard I/O, stderr for errors, structured logging.
   - **Compliance**: CLI exposes `--gpu` flag, logs warning/errors to `stderr` and progress updates to `stderr` (or structured JSON).
3. **Specification-Driven Development**:
   - **Requirement**: Tests written and approved before implementation starts.
   - **Compliance**: We will write unit tests for config propagation and CLI integration tests in `tests/` before writing the actual GPU logic.
4. **Contract-Based Integration**:
   - **Requirement**: Focus on library/CLI contract boundaries.
   - **Compliance**: Interface contracts for API options and CLI flags are strictly defined and validated.
5. **Absolute Simplicity & YAGNI**:
   - **Requirement**: Prioritize simplicity, avoid over-engineering.
   - **Compliance**: The implementation will load pre-compiled GPU kernels or utilize `wgpu` directly without writing complex runtime shader compilers.

## Project Structure

### Documentation (this feature)

```text
specs/004-gpu-voxel-repair/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
└── contracts/
    ├── cli.json         # CLI contract definition
    └── api.json         # API library contract definition
```

### Source Code (repository root)

```text
src/
├── cli/
│   ├── main.rs          # CLI argument parsing (--gpu, --gpu-backend)
│   └── runner.rs        # Run CLI with GPU config
├── lib/
│   ├── error.rs         # Stl23mfError enum adding GpuOutOfMemory
│   ├── repair/
│   │   ├── mod.rs       # RepairConfig embedding GpuConfig (use_gpu, backend)
│   │   ├── engine.rs    # Repair engine executing GPU remesh
│   │   ├── voxel.rs     # Voxel remesh orchestrator using GPU module
│   │   ├── gpu.rs       # New module for GPU initialization, memory, fallback
│   │   └── gpu/
│   │       ├── cuda_kernels.ptx    # Pre-compiled PTX compute kernel
│   │       └── vulkan_kernels.wgsl # WGSL compute shader
```

**Structure Decision**: Option 1: Single project. All source code is organized within the existing Rust workspace under `src/cli/` and `src/lib/`.

## Complexity Tracking

> **No violations of the Constitution identified.**
