# Tasks: Conditional Mesh Repair (stl23mf)

**Input**: Design documents from `/specs/002-conditional-mesh-repair/`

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

- [ ] T001 Configure project directory structure and check dependency status in Cargo.toml
- [ ] T002 [P] Verify project linting and formatting settings in Cargo.toml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T003 Create public Rust API structures in src/lib/diagnostics/mod.rs
- [ ] T004 [P] Add custom error variants in src/lib/error.rs
- [ ] T005 [P] Add unit test skeleton in tests/contract/diagnostics_tests.rs

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Defect-Based Conditional Repair (Priority: P1) 🎯 MVP

**Goal**: Pre-repair checks and conditional bypass if no defects exist.

**Independent Test**: Convert a completely manifold STL file and verify that the execution log shows "No defects detected; skipping repair pipeline" and that the geometry is copied directly.

### Tests for User Story 1 (MANDATORY) ⚠️

> **NOTE: Write these tests FIRST, ensure they FAIL before implementation**

- [ ] T006 [P] [US1] Create unit/contract tests for pre-repair analysis in tests/unit/diagnostics_tests.rs
- [ ] T007 [P] [US1] Create integration test for conditional repair in tests/integration/conditional_repair_tests.rs

### Implementation for User Story 1

- [ ] T008 [US1] Implement basic defect count topology check algorithms in src/lib/diagnostics/mod.rs
- [ ] T009 [US1] Integrate pre-repair check into RepairEngine in src/lib/repair/engine.rs
- [ ] T010 [US1] Update CLI pipeline to invoke check in src/cli/runner.rs

**Checkpoint**: At this point, User Story 1 should be fully functional and testable independently.

---

## Phase 4: User Story 2 - Selective Error Correction (Priority: P2)

**Goal**: Repair only the specific types of errors detected.

**Independent Test**: Convert a mesh containing only planar holes and verify that only planar hole filling is executed.

### Tests for User Story 2 (MANDATORY) ⚠️

- [ ] T011 [P] [US2] Create unit tests for selective error correction configuration in tests/unit/selective_repair_tests.rs
- [ ] T012 [P] [US2] Create integration tests for selective repair options in tests/integration/selective_repair_tests.rs

### Implementation for User Story 2

- [ ] T013 [US2] Implement all 8 category check algorithms in src/lib/diagnostics/mod.rs
- [ ] T014 [US2] Implement selective repair execution logic in src/lib/repair/mod.rs
- [ ] T015 [US2] Update RepairEngine::repair in src/lib/repair/engine.rs
- [ ] T016 [US2] Add the --repair-only CLI argument flag parser in src/cli/main.rs
- [ ] T017 [US2] Wire the --repair-only config in src/cli/runner.rs

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently.

---

## Phase 5: User Story 3 - Detailed Diagnostic Reporting (Priority: P3)

**Goal**: Display a FormWare-like summary table on console and JSON log.

**Independent Test**: Run with `--log-format json` on a broken STL file, verify exact counts of each error type.

### Tests for User Story 3 (MANDATORY) ⚠️

- [ ] T018 [P] [US3] Create tests for diagnostic formatting and JSON logging in tests/integration/diagnostics_logging_tests.rs

### Implementation for User Story 3

- [ ] T019 [US3] Implement FormWare-inspired diagnostic console logging in src/cli/runner.rs
- [ ] T020 [US3] Add JSON-structured logging format support for diagnostics in src/lib/logging/json.rs

**Checkpoint**: All user stories should now be independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T021 [P] Fix existing broken test test_hole_filling in tests/repair_tests.rs
- [ ] T022 [P] Fix silent false positive test in tests/voxel_tests.rs
- [ ] T023 Run quickstart.md validation script in specs/002-conditional-mesh-repair/quickstart.md
- [ ] T024 Perform final clippy, rustfmt, and cargo test run

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3+)**: All depend on Foundational phase completion
  - User stories can then proceed in parallel (if staffed)
  - Or sequentially in priority order (P1 → P2 → P3)
- **Polish (Final Phase)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - May integrate with US1 but should be independently testable
- **User Story 3 (P3)**: Can start after Foundational (Phase 2) - May integrate with US1/US2 but should be independently testable

### Parallel Opportunities

- All Setup tasks marked [P] can run in parallel
- All Foundational tasks marked [P] can run in parallel (within Phase 2)
- All tests for a user story marked [P] can run in parallel
- Different user stories can be worked on in parallel by different team members

---

## Parallel Example: User Story 1

```bash
# Launch all tests for User Story 1 together:
Task: "Create unit/contract tests for pre-repair analysis in tests/unit/diagnostics_tests.rs"
Task: "Create integration test for conditional repair in tests/integration/conditional_repair_tests.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: Test User Story 1 independently
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP!)
3. Add User Story 2 → Test independently → Deploy/Demo
4. Add User Story 3 → Test independently → Deploy/Demo
5. Each story adds value without breaking previous stories
