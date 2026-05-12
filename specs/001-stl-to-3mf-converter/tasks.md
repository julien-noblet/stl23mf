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

**Purpose**: Project initialization and basic structure

- [x] T001 Create Rust workspace with `lib` and `cli` crates in repository root
- [x] T002 [P] Configure `Cargo.toml` with dependencies: `lib3mf`, `stl_io`, `baby_shark`, `rayon`, `memmap2`, `clap`, `serde`
- [x] T003 [P] Configure CI linting with `clippy` and formatting with `rustfmt`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T004 Implement core geometric types (`Mesh`, `Triangle`, `Vertex`) in `src/lib/models/mesh.rs`
- [x] T005 [P] Implement custom error types and `Stl23mfError` enum in `src/lib/error.rs`
- [x] T006 [P] Setup base logging and JSON logging structures in `src/lib/logging/`
- [x] T007 Implement basic STL I/O foundation using `stl_io` in `src/lib/conversion/stl.rs`
- [x] T008 Implement basic 3MF I/O foundation using `lib3mf` in `src/lib/conversion/threemf.rs`

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Single File Conversion with Repair (Priority: P1) 🎯 MVP

**Goal**: Convert a single STL file to a clean, manifold 3MF file with hybrid repair.

**Independent Test**: Run `stl23mf broken.stl` and verify `broken.3mf` is watertight and viewable in a slicer.

### Tests for User Story 1 (MANDATORY) ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [x] T009 [P] [US1] Create unit tests for topological repair (hole filling) in `tests/unit/repair_tests.rs`
- [x] T010 [P] [US1] Create unit tests for voxel-based repair (MDC) in `tests/unit/voxel_tests.rs`
- [x] T011 [US1] Create integration test for STL -> 3MF conversion in `tests/integration/conversion_tests.rs`

### Implementation for User Story 1

- [x] T012 [P] [US1] Implement topological repair algorithms in `src/lib/repair/topological.rs`
- [x] T013 [P] [US1] Implement voxelization and MDC using `baby_shark` in `src/lib/repair/voxel.rs`
- [x] T014 [US1] Implement hybrid repair orchestration logic in `src/lib/repair/engine.rs`
- [x] T015 [US1] Implement CLI handling for single file input and basic flags in `src/cli/main.rs`
- [x] T016 [US1] Integrate conversion and repair pipeline in `src/lib/conversion/mod.rs`


**Checkpoint**: MVP Complete - Single file conversion and robust repair are functional.

---

## Phase 4: User Story 2 - Bulk Recursive Processing (Priority: P2)

**Goal**: Process entire folders of STL files recursively with directory mirroring.

**Independent Test**: Run `stl23mf ./input_dir -r -o ./output_dir` and verify mirrored directory structure.

### Tests for User Story 2 (MANDATORY) ⚠️

- [x] T017 [P] [US2] Create integration tests for recursive directory traversal in `tests/integration/batch_tests.rs`
- [x] T018 [P] [US2] Create tests for output path mirroring and overwrite protection

### Implementation for User Story 2

- [x] T019 [P] [US2] Implement file discovery and recursive traversal logic in `src/cli/discovery.rs`
- [x] T020 [US2] Implement output path calculation and target directory creation
- [x] T021 [US2] Add CLI support for `--recursive`, `--output-folder`, and `--overwrite` flags
- [x] T022 [US2] Integrate batch processing loop with the conversion pipeline

**Checkpoint**: Batch processing functional with safety controls and structure mirroring.

---

## Phase 5: User Story 3 - High-Performance & Low-Resource Operation (Priority: P3)

**Goal**: Utilize multi-core CPUs for batch processing and limit RAM usage for large files.

**Independent Test**: Process 2GB STL on 8-core CPU; verify parallel usage and memory ceiling < 512MB.

### Tests for User Story 3 (MANDATORY) ⚠️

- [x] T023 [P] [US3] Create performance benchmarks for mesh processing in `benches/mesh_bench.rs`
- [x] T024 [P] [US3] Create memory stress tests for the repair engine under low-memory mode

### Implementation for User Story 3

- [x] T025 [P] [US3] Implement parallel batch runner using `rayon` in `src/cli/runner.rs`
- [x] T026 [US3] Implement memory-mapped file reading for STL using `memmap2` in `src/lib/conversion/stl.rs`
- [x] T027 [US3] Implement `--low-memory` mode with chunked voxel processing in `src/lib/repair/voxel.rs`
- [x] T028 [US3] Add CLI support for `--parallel`, `--threads`, and `--low-memory` flags

**Checkpoint**: Performance optimizations complete for both high-end workstations and restricted devices.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Advanced features, final documentation, and audit.

- [x] T029 [P] Implement multipart assembly preservation in `src/lib/conversion/threemf.rs`
- [x] T030 [P] Implement color and texture preservation during repair
- [x] T031 [P] Implement `--log-format json` for all CLI events in `src/lib/logging/`
- [x] T032 Finalize `README.md` and `quickstart.md` with verified examples
- [x] T033 Perform final ISO/ASTM 52915 compliance audit on generated 3MF files

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Setup (T001-T003).
- **User Stories (Phase 3+)**: All depend on Foundational (Phase 2) completion.
  - US1 (Phase 3) is the MVP and should be prioritized.
  - US2 and US3 can proceed in parallel once US1 core logic is stable.
- **Polish (Final Phase)**: Depends on all user stories.

### User Story Dependencies

- **User Story 1**: Foundation for all repair logic.
- **User Story 2**: Depends on US1 for individual file processing logic.
- **User Story 3**: Enhances both US1 (mmap) and US2 (parallelism).

---

## Parallel Execution Examples per Story

### User Story 1 (MVP)
```bash
# Implement repair algorithms in parallel:
Task: "Implement topological repair algorithms in src/lib/repair/topological.rs"
Task: "Implement voxelization and MDC using baby_shark in src/lib/repair/voxel.rs"
```

### User Story 2 (Bulk)
```bash
# Implement discovery and traversal in parallel with tests:
Task: "Create integration tests for recursive directory traversal in tests/integration/batch_tests.rs"
Task: "Implement file discovery and recursive traversal logic in src/cli/discovery.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1)
1. Complete Phase 1 & 2 to establish the Rust workspace and core models.
2. Focus on Phase 3 (US1) to deliver a functional single-file repair tool.
3. Validate with the "Independent Test" (converting a broken STL).

### Incremental Delivery
1. Add recursive folder support (US2) to enable production-scale automation.
2. Optimize for performance and low-resource environments (US3).
3. Finalize with advanced 3MF features (multicolor/assemblies).

---

## Notes

- [P] tasks can run in parallel as they touch different files/logic.
- [USX] labels ensure traceability to the feature specification.
- **MANDATORY**: All repair logic must have failing tests before implementation.
