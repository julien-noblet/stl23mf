# Implementation Plan: Voxel Repair Progress Bar (stl23mf)

**Branch**: `003-voxel-repair-progress` | **Date**: 2026-07-19 | **Spec**: [specs/003-voxel-repair-progress/spec.md](specs/003-voxel-repair-progress/spec.md)

**Input**: Feature specification from `/specs/003-voxel-repair-progress/spec.md`

## Summary

The `stl23mf` application will be extended to provide progress feedback during voxel-based repair operations. For chunked voxel repair, the progress bar will update incrementally as each spatial chunk is completed. For global voxel repair, it will display the active stage of processing. The progress bar will be printed to `stderr` and only enabled on interactive TTY terminals. When running with `--log-format json`, visual elements will be disabled, and structured JSON progress updates will be emitted instead.

## Technical Context

**Language/Version**: Rust 1.75+

**Primary Dependencies**: `baby_shark`, `indicatif`, `clap`, `serde`, `serde_json`, `log`.

**Storage**: N/A (Filesystem-based)

**Testing**: `cargo test` (Unit/Integration); validating output redirection behaves correctly.

**Target Platform**: Linux (x86_64/ARM), Windows, macOS

**Project Type**: CLI tool powered by a core geometry library

**Performance Goals**: < 1% overhead on voxel remeshing operations.

**Constraints**: Must only write to `stderr`. Must gracefully degrade when not a TTY. Must emit structured JSON logs if log format is JSON.

**Scale/Scope**: Covers global voxel remeshing (single operation progress tracking) and low-memory chunked voxel remeshing (iterative progress tracking).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

1. **Library-First**: The core progress tracking state and callbacks MUST be defined in the core library `libstl23mf` (in `src/lib/repair/voxel.rs` or `src/lib/repair/progress.rs`) so that the library remains independent of `indicatif` or console rendering.
2. **CLI-First**: The `stl23mf` CLI MUST instantiate the progress reporter, manage interactive rendering with `indicatif` on `stderr`, and format structured JSON progress logs if requested.
3. **Specification-Driven Development**: Tests for progress tracking (e.g. callback invocation count and JSON payload validity) must be written before final implementation.
4. **Contract-Based Integration**: The API boundary between the repair loop and the CLI interface utilizes a standard progress update trait or thread-safe callback.
5. **Absolute Simplicity & YAGNI**: Keep the implementation straightforward; use `indicatif` for terminal display and standard logging for JSON mode. Avoid custom multithreading or complex rendering logic.

## Project Structure

### Documentation (this feature)

```text
specs/003-voxel-repair-progress/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
└── contracts/           # Phase 1 output
    └── api.md           # API/CLI contract definition
```

### Source Code (repository root)

```text
src/
├── lib/                 # Core geometry & repair library
│   ├── repair/          # Voxel repair progress interface & callback hooks
│   │   ├── progress.rs  # Progress state definitions & reporting traits
│   │   ├── voxel.rs     # Hooking the progress reporter into voxel loops
│   │   └── mod.rs
│   └── ...
└── cli/                 # CLI entry point (main.rs, runner.rs)
    └── runner.rs        # Render indicatif progress bars & handle JSON formatting

tests/
├── contract/            # Progress callback and JSON format contract tests
├── integration/         # Redirection and CLI end-to-end tests
└── unit/                # Unit tests for progress tracker state
```

**Structure Decision**: Single project layout matching the existing structure. Progress interfaces are defined in the core library (`src/lib/repair/progress.rs`), keeping it separate from CLI rendering details (`src/cli/runner.rs`) to uphold the Library-First principle.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| None | N/A | N/A |
