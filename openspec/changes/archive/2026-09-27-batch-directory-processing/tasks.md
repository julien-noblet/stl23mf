# Tasks

## 1. Dependencies and Data Structures

- [x] 1.1 Add `walkdir` and `comfy-table` to `Cargo.toml` dependencies and verify `cargo check` succeeds
- [x] 1.2 Implement `BatchItemReport`, `BatchAction`, `BatchStatus`, and `BatchSummary` data structures with human-readable file size formatting in `src/batch.rs`, and verify with unit tests

## 2. Directory Traversal and File Operations

- [x] 2.1 Implement recursive directory scanning ignoring symlinks (`follow_links = false`) and relative path computation in `src/batch.rs`, and verify with unit tests
- [x] 2.2 Implement unhandled non-3D file copying and target subfolder creation for output directories in `src/batch.rs`, and verify with unit tests

## 3. Overwrite Safety and Batch Execution

- [x] 3.1 Implement overwrite safety with interactive user prompt `[y/N]` and `--force` bypass in `src/batch.rs`, and verify with unit tests
- [x] 3.2 Implement sequential mesh conversion, repair application, error handling, and report collection in `BatchProcessor` in `src/batch.rs`, and verify with unit tests

## 4. Reporting and CLI Integration

- [x] 4.1 Implement console summary table rendering with `comfy-table` in `src/batch.rs` displaying file paths, types, actions, before/after sizes, and repair metrics
- [x] 4.2 Update `src/main.rs` to add `--force` / `-f` flag, automatically detect directory input vs file input, and delegate to `BatchProcessor`
- [x] 4.3 Add integration tests in `tests/integration_batch_processing.rs` validating recursive directory processing, output mirroring, unhandled file copies, `--force` flag, and symlink skipping; verify with `cargo test`
