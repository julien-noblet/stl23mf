# Tasks: stl23mf (STL to 3MF Converter & Repair)

**Input**: Design documents from `/specs/001-stl-to-3mf-converter/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Tests are MANDATORY according to the project constitution (Principle III: Specification-Driven Development). Always include test tasks and ensure they are executed before implementation.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and environment setup.

- [ ] T001 Create Rust workspace with `lib` and `cli` crates in repository root
- [ ] T002 [P] Configure `Cargo.toml` with dependencies: `lib3mf-core`, `stl_io`, `tessellation`, `rayon`, `memmap2`, `clap`, `serde`
- [ ] T003 [P] Configure CI linting with `clippy` and formatting with `rustfmt`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure and data types required by all stories.

- [ ] T004 Implement core geometric types (Mesh, Object, Assembly) in `src/lib/models/`
- [ ] T005 [P] Implement custom error types and `Stl23mfError` enum in `src/lib/error.rs`
- [ ] T006 Implement STL I/O wrapper using `stl_io` in `src/lib/conversion/stl.rs`
- [ ] T007 Implement 3MF I/O foundation using `lib3mf-core` in `src/lib/conversion/threemf.rs`
- [ ] T008 [P] Setup base logging and JSON logging structures in `src/lib/logging/`

**Checkpoint**: Foundation ready - Core I/O and data structures are stable.

---

## Phase 3: User Story 1 - Single File Conversion with Repair (Priority: P1) 🎯 MVP

**Goal**: Convert a single STL/3MF file with hybrid repair logic.

**Independent Test**: Run `stl23mf broken.stl` and verify `broken.3mf` is watertight and manifold.

### Tests for User Story 1 (MANDATORY) ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T009 [P] [US1] Create unit tests for topological repair (hole filling) in `tests/unit/repair_tests.rs`
- [ ] T010 [P] [US1] Create unit tests for voxel-based repair (MDC) in `tests/unit/voxel_tests.rs`
- [ ] T011 [US1] Create integration test for STL -> 3MF conversion in `tests/integration/conversion_tests.rs`

### Implementation for User Story 1

- [ ] T012 [P] [US1] Implement topological repair algorithms in `src/lib/repair/topological.rs`
- [ ] T013 [P] [US1] Implement voxelization and Manifold Dual Contouring (MDC) using `tessellation` in `src/lib/repair/voxel.rs`
- [ ] T014 [US1] Implement hybrid repair orchestration logic in `src/lib/repair/engine.rs`
- [ ] T015 [US1] Implement basic CLI handling for single file input in `src/cli/main.rs`
- [ ] T016 [US1] Integrate repair engine into the conversion pipeline

**Checkpoint**: MVP Complete - Single file conversion and robust repair are functional.

---

## Phase 4: User Story 2 - Bulk Recursive Processing (Priority: P2)

**Goal**: Process directories recursively with output management.

**Independent Test**: Run `stl23mf ./input -r -o ./output` and verify mirrored directory structure.

### Tests for User Story 2 (MANDATORY) ⚠️

- [ ] T017 [P] [US2] Create integration tests for recursive directory discovery in `tests/integration/batch_tests.rs`
- [ ] T018 [P] [US2] Create tests for overwrite protection and `--overwrite` flag behavior

### Implementation for User Story 2

- [ ] T019 [P] [US2] Implement file discovery and recursive traversal in `src/cli/discovery.rs`
- [ ] T020 [US2] Implement output path mirroring and target directory creation logic
- [ ] T021 [US2] Add CLI support for `--recursive`, `--output-folder`, and `--overwrite` using `clap`
- [ ] T022 [US2] Implement file existence checks and error reporting for collisions

**Checkpoint**: Batch processing functional with safety controls.

---

## Phase 5: User Story 3 - High-Performance & Low-Resource Operation (Priority: P3)

**Goal**: Parallel processing and memory optimization for large files.

**Independent Test**: Process 2GB STL on 8-core CPU; verify parallel core usage and memory ceiling.

### Tests for User Story 3 (MANDATORY) ⚠️

- [ ] T023 [P] [US3] Create performance benchmarks for mesh processing in `benches/mesh_bench.rs`
- [ ] T024 [P] [US3] Create memory stress tests for the voxelization engine

### Implementation for User Story 3

- [ ] T025 [P] [US3] Implement parallel batch runner using `rayon` in `src/cli/runner.rs`
- [ ] T026 [US3] Implement memory-mapped file reading for STL using `memmap2`
- [ ] T027 [US3] Implement `--low-memory` mode with chunked voxel processing in `src/lib/repair/voxel.rs`
- [ ] T028 [US3] Optimize vertex deduplication for large meshes using spatial hashing

**Checkpoint**: High-performance optimizations complete for workstation and small devices.

---

## Phase 6: Advanced 3MF Features & Compliance

**Purpose**: Support for complex 3MF assemblies and standards.

- [ ] T029 [P] [US4] Implement multipart assembly preservation in `src/lib/conversion/threemf.rs`
- [ ] T030 [P] [US4] Implement color, material, and texture preservation
- [ ] T031 [P] [US4] Implement metadata and slicer settings retention
- [ ] T032 [US4] Add CLI flag `--keep-metadata` and integration in the repair pipeline
- [ ] T033 [US4] Implement automated ISO/ASTM 52915 validation on 3MF export

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Logging, error handling refinements, and final documentation.

- [ ] T034 [P] Implement `--log-format json` for all CLI events
- [ ] T035 Implement `--fail-fast` logic in the batch processing loop
- [ ] T036 Finalize `README.md` and `quickstart.md` with verified examples
- [ ] T037 Perform final end-to-end audit against all specification success criteria

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Phase 1 completion.
- **User Stories (Phase 3+)**: All depend on Phase 2 completion.
  - US1 (Phase 3) is the MVP and must be completed first.
  - US2 and US3 can proceed in parallel once US1 core logic is stable.
- **Polish (Final Phase)**: Depends on all user stories being functional.

### Implementation Strategy

1. **MVP First**: Complete Phase 1-3. This delivers the core conversion and repair value.
2. **Batch & Safety**: Complete Phase 4 to enable production-scale automation.
3. **Optimization**: Complete Phase 5 for handling massive files and Pi-like devices.
4. **Standards Compliance**: Complete Phase 6 to ensure industrial-grade output.

---

## Notes

- [P] tasks can be worked on concurrently if multiple developers are available.
- Every user story is designed to be an independently testable increment.
- **MANDATORY**: Verify that tests fail before implementing the corresponding feature.
- Use `lib3mf-core` paranoid validation to ensure ISO compliance.
