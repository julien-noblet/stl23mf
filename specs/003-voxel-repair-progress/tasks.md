# Tasks: Voxel Repair Progress Bar (stl23mf)

**Input**: Design documents from `/specs/003-voxel-repair-progress/`

**Prerequisites**: plan.md (required), spec.md (required for user stories), research.md, data-model.md, contracts/

**Tests**: Tests are MANDATORY according to the project constitution (Principle III: Specification-Driven Development). Always include test tasks and ensure they are executed before implementation.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `src/`, `tests/` at repository root
- Paths shown below assume single project layout per plan.md structure

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Configure project directory structure and check dependency status of `indicatif` in Cargo.toml
- [x] T002 [P] Verify project linting and formatting settings in Cargo.toml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T003 Create public Rust progress reporting interface definitions in src/lib/repair/progress.rs
- [x] T004 [P] Add unit test skeleton for progress verification in tests/unit/progress_tests.rs

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Chunked Voxel Repair Progress (Priority: P1) 🎯 MVP

**Goal**: Incremental progress tracking and terminal bar rendering during low-memory chunked voxel remeshing.

**Independent Test**: Run voxel repair with `--low-memory` and verify that the progress bar updates incrementally for each chunk.

### Tests for User Story 1 (MANDATORY) ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [x] T005 [P] [US1] Create unit tests verifying progress callback updates are invoked with correct chunk counts and increasing progress ratio in tests/unit/progress_tests.rs
- [x] T006 [P] [US1] Create integration tests verifying interactive TTY progress rendering in tests/integration/progress_display_tests.rs

### Implementation for User Story 1

- [x] T007 [US1] Update the signature of `repair_voxel_with_mode` to accept progress callbacks in src/lib/repair/voxel.rs
- [x] T008 [US1] Update callers of `repair_voxel_with_mode` in src/lib/repair/voxel.rs, src/lib/repair/engine.rs, and src/lib/repair/mod.rs to forward progress callback parameters
- [x] T009 [US1] Implement progress callback triggers inside the chunked remeshing loop in src/lib/repair/voxel.rs
- [x] T010 [US1] Implement the console-based progress rendering inside the CLI runner in src/cli/runner.rs to initialize and update the `indicatif::ProgressBar`

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently.

---

## Phase 4: User Story 2 - Global Voxel Repair Progress (Priority: P2)

**Goal**: Progress stage updates during single-pass global voxel remeshing.

**Independent Test**: Run global voxel repair and verify that the progress display changes stage descriptions.

### Tests for User Story 2 (MANDATORY) ⚠️

- [x] T011 [P] [US2] Create unit tests verifying global remeshing stages ("Global remeshing", "Boundary hole filling", "Repair complete") in tests/unit/progress_tests.rs

### Implementation for User Story 2

- [x] T012 [US2] Implement progress callback triggers for global remeshing, hole-filling, and completion stages in src/lib/repair/voxel.rs
- [x] T013 [US2] Update the progress bar callback in src/cli/runner.rs to display the current stage description

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently.

---

## Phase 5: User Story 3 - Non-TTY and Pipeline Redirection (Priority: P3)

**Goal**: Disable visual elements in non-TTY terminals and emit structured JSON logs.

**Independent Test**: Redirect stderr to a file or run in JSON log mode, and verify that no escape characters exist in the output log.

### Tests for User Story 3 (MANDATORY) ⚠️

- [x] T014 [P] [US3] Create integration tests verifying non-TTY output safety and structured JSON progress formats in tests/integration/progress_display_tests.rs

### Implementation for User Story 3

- [x] T015 [US3] Implement TTY checking using `is_terminal()` on `stderr` to disable visual progress rendering in non-interactive terminals in src/cli/runner.rs
- [x] T016 [US3] Implement JSON log serialization and emission for progress events when the JSON log format is enabled in src/cli/runner.rs

**Checkpoint**: All user stories should now be independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final validations and code cleanup

- [x] T017 Run quickstart.md validation scenario tests in specs/003-voxel-repair-progress/quickstart.md
- [x] T018 Perform final clippy linting check, formatting formatting check, and cargo test run

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: Can start immediately.
- **Foundational (Phase 2)**: Depends on Setup. Blocks all User Stories.
- **User Stories (Phase 3+)**: All depend on Foundational completion. Can run sequentially (US1 -> US2 -> US3) or in parallel.
- **Polish (Phase 6)**: Depends on all User Stories being complete.

### Parallel Opportunities

- All Phase 1 and Phase 2 tasks marked with `[P]` can run in parallel.
- All test tasks marked with `[P]` can run in parallel.
- Once Phase 2 is complete, US1, US2, and US3 tasks can be implemented in parallel if staffed by different developers.

---

## Parallel Example: User Story 1

```bash
# Launch test tasks for User Story 1 in parallel:
Task: "Create unit tests verifying progress callback updates are invoked with correct chunk counts and increasing progress ratio in tests/unit/progress_tests.rs"
Task: "Create integration tests verifying interactive TTY progress rendering in tests/integration/progress_display_tests.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 (Setup) and Phase 2 (Foundational).
2. Write US1 tests and run them to ensure they fail in the expected way (TDD).
3. Implement US1 and verify that the tests pass.
4. Validate US1 independently in a terminal.
5. Proceed to US2.
