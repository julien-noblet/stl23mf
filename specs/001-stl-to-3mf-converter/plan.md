# Implementation Plan: stl23mf (STL to 3MF Converter & Repair)

**Branch**: `001-stl-3mf-converter` | **Date**: 2026-05-12 | **Spec**: [specs/001-stl-to-3mf-converter/spec.md](specs/001-stl-to-3mf-converter/spec.md)

**Input**: Feature specification from `/specs/001-stl-to-3mf-converter/spec.md`

## Summary

The `stl23mf` application is a high-performance CLI tool for converting STL files to ISO/ASTM 52915 compliant 3MF files, with robust mesh repair capabilities. It implements a hybrid repair strategy (topological + voxel remeshing) to achieve "3DBuilder-level" quality while preserving complex 3MF data (multicolor, assemblies, media, and slicer settings).

## Technical Context

**Language/Version**: Rust 1.75+

**Primary Dependencies**: `lib3mf-core`, `stl_io`, `tessellation` (MDC), `rayon` (parallelism), `memmap2` (large files).

**Storage**: N/A (Filesystem-based)

**Testing**: `cargo test` (Unit/Integration); Property-based testing for geometry (`proptest`).

**Target Platform**: Linux (x86_64/ARM), Windows, macOS

**Project Type**: CLI tool powered by a core geometry library

**Performance Goals**: 1GB STL conversion in < 5 minutes on 8-core CPU; Parallel by default.

**Constraints**: < 512MB RAM peak in `--low-memory` mode for 500MB files.

**Scale/Scope**: Large file support (streaming/mmap); Recursive folder processing; Multipart/Multicolor 3MF.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

1. **Library-First**: Core repair and conversion logic MUST be implemented as a standalone library (`libstl23mf`).
2. **CLI-First**: The `stl23mf` CLI MUST follow standard text I/O and support `--log-format json`.
3. **Specification-Driven Development**: TDD is mandatory; all repair edge cases MUST have failing tests before implementation.
4. **Contract-Based Integration**: The library interface MUST have stable contracts.
5. **Simplicity & YAGNI**: Avoid complex UI; focus on robust geometry processing and standards compliance.

## Project Structure

### Documentation (this feature)

```text
specs/001-stl-to-3mf-converter/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
└── tasks.md             # Phase 2 output
```

### Source Code (repository root)

```text
src/
├── lib/                 # Core geometry & repair library
│   ├── conversion/      # STL/3MF handling
│   ├── repair/          # Hybrid repair engine
│   └── models/          # Mesh & 3MF entities
├── cli/                 # CLI entry point (stl23mf)
└── bin/                 # Executable entry points

tests/
├── contract/            # Library API contracts
├── integration/         # CLI end-to-end tests
└── unit/                # Core logic tests
```

**Structure Decision**: Single project with library and CLI components. Core logic is isolated in `src/lib/` to satisfy Library-First principle.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |
