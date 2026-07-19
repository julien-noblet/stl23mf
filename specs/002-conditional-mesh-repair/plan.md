# Implementation Plan: Conditional Mesh Repair (stl23mf)

**Branch**: `002-conditional-mesh-repair` | **Date**: 2026-07-19 | **Spec**: [specs/002-conditional-mesh-repair/spec.md](specs/002-conditional-mesh-repair/spec.md)

**Input**: Feature specification from `/specs/002-conditional-mesh-repair/spec.md`

## Summary

The `stl23mf` application will be extended to perform a pre-repair analysis pass that counts and categorizes mesh defects into 8 distinct categories. The repair pipeline will conditionally run "only" if defects are detected, and it will execute "only" the specific topological or voxel repair routines required to correct the detected error categories. Clean meshes will skip repair entirely, while multi-object assemblies will be checked and repaired per object. If targeted repairs fail or are topologically blocked by unselected errors, the operation will fail fast, exit with a non-zero code, and write no output file.

## Technical Context

**Language/Version**: Rust 1.75+

**Primary Dependencies**: `lib3mf`, `stl_io`, `baby_shark`, `rayon`, `memmap2`, `clap`, `serde`.

**Storage**: N/A (Filesystem-based)

**Testing**: `cargo test` (Unit/Integration); Property-based testing for geometry (`proptest`).

**Target Platform**: Linux (x86_64/ARM), Windows, macOS

**Project Type**: CLI tool powered by a core geometry library

**Performance Goals**: < 1 second for pre-repair check on a 10MB STL file; 0 overhead for defect-free STL files.

**Constraints**: 0 extra memory allocation for checks on valid meshes.

**Scale/Scope**: 8 error categories (Naked edges, Planar holes, Non-Planar holes, Non-Manifold edges, Inverted normals, Duplicate faces, Degenerate faces, Disjoint shells).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

1.  **Library-First**: Core diagnostics and selective repair logic MUST be implemented in the core library `libstl23mf` (in `src/lib/diagnostics/` and `src/lib/repair/`).
2.  **CLI-First**: The `stl23mf` CLI MUST expose the pre-repair analysis results, support JSON logs (`--log-format json`), and provide `--repair-only` command controls.
3.  **Specification-Driven Development**: TDD is mandatory; write unit and contract tests for the 8 defect types and selective repair dispatcher before implementing them.
4.  **Contract-Based Integration**: Integration between CLI and library relies on the defined `diagnostics::analyze_mesh` and `repair::repair_selective` API contracts.
5.  **Absolute Simplicity & YAGNI**: Skip repair immediately if 0 defects are detected to avoid unnecessary processing and geometric mutations.

## Project Structure

### Documentation (this feature)

```text
specs/002-conditional-mesh-repair/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   └── api.md           # Interface contracts
└── tasks.md             # Phase 2 output (created later)
```

### Source Code (repository root)

```text
src/
├── lib/                 # Core geometry & repair library
│   ├── diagnostics/     # Pre-repair analysis, defect counting (8 categories)
│   ├── repair/          # Selective repair engine & dispatcher
│   ├── models/          # Mesh & 3MF entities
│   └── conversion/      # STL/3MF handling
└── cli/                 # CLI entry point (main.rs, discovery.rs, runner.rs)

tests/
├── contract/            # Library API contracts
├── integration/         # CLI end-to-end tests
└── unit/                # Core logic tests
```

**Structure Decision**: Single project layout matching the existing crate structure. Core diagnostics and selective repair are isolated in `src/lib/diagnostics/` and `src/lib/repair/` to satisfy the Library-First principle.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| None | N/A | N/A |
