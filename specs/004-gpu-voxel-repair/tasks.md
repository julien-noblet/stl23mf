# Tasks: GPU-Accelerated Voxel Repair

**Input**: Design documents from `/specs/004-gpu-voxel-repair/`

**Prerequisites**: plan.md (required), spec.md (required), research.md, data-model.md, contracts/

**Tests**: TDD is required by the project constitution. Test tasks are included and must be written first to fail before implementation.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

* **[P]**: Can run in parallel (different files, no dependencies)
* **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
* Exact file paths are included in descriptions.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure.

* [X] T001 Add `cudarc` and `wgpu` dependencies to `Cargo.toml`
* [X] T002 [P] Add GpuOutOfMemory and GpuInitFailed variants to error enum in `src/lib/error.rs`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core configuration, structs, and TDD tests that must be complete before any user story can be implemented.

* [X] T003 Define `GpuBackend` and `GpuConfig` structs in `src/lib/repair/mod.rs`
* [X] T004 Create `gpu.rs` module stub with initialization and placeholder function signatures in `src/lib/repair/gpu.rs`
* [X] T005 [P] Create unit tests for GPU config parsing and backend selection in `tests/unit/test_gpu_config.rs` (TDD: must fail before T006/T007)
* [X] T006 [P] Expose `--gpu` and `--gpu-backend` options using clap in `src/cli/main.rs`
* [X] T007 Propagate GPU configuration from main CLI to the repair runner in `src/cli/runner.rs` and `src/lib/repair/engine.rs`

---

## Phase 3: User Story 1 - GPU-Accelerated Voxel Repair (Priority: P1) 🎯 MVP

**Goal**: Execute voxelization and remeshing on the GPU via CUDA (primary) or Vulkan/WebGPU (alternative) and output a clean manifold mesh.

**Independent Test**: Run `cargo run --release -- --gpu input.stl output.3mf` on a CUDA-enabled machine and verify that GPU is used and output has 0 open edges.

### Tests for User Story 1 (TDD)
* [X] T008 [P] [US1] Create integration test mocking GPU execution and validating successful output in `tests/integration/test_gpu_remesh.rs`
* [X] T009 [P] [US1] Create unit test verifying 0-triangle / 0-vertex input mesh bypasses GPU in `tests/unit/test_gpu_empty_mesh.rs`

### Implementation for User Story 1
* [X] T010 [P] [US1] Implement CUDA compute kernel / PTX bundle for voxelization in `src/lib/repair/gpu/cuda_kernels.ptx`
* [X] T011 [P] [US1] Implement Vulkan/WebGPU compute shader in WGSL in `src/lib/repair/gpu/vulkan_kernels.wgsl`
* [X] T012 [US1] Implement 0-triangle / empty mesh bypass guard in `src/lib/repair/gpu.rs`
* [X] T013 [US1] Implement GPU buffer allocation, mesh uploading, and memory management in `src/lib/repair/gpu.rs`
* [X] T014 [US1] Implement Marching Cubes / manifold mesh reconstruction in `src/lib/repair/gpu.rs`
* [X] T015 [US1] Integrate GPU execution manager into main voxel remeshing pipeline in `src/lib/repair/voxel.rs`
* [X] T016 [US1] Implement immediate termination on VRAM OOM error detection in `src/lib/repair/gpu.rs`

---

## Phase 4: User Story 2 - Graceful CPU Fallback on Missing GPU or Driver (Priority: P2)

**Goal**: Warn and fall back to CPU remeshing if hardware/driver is missing or CUDA init fails.

**Independent Test**: Disable Nvidia driver load (`LD_LIBRARY_PATH=/nonexistent`) and run with `--gpu`; check `stderr` for warning and verify CPU repair completes successfully.

### Tests for User Story 2 (TDD)
* [X] T017 [P] [US2] Create integration test verifying CPU fallback triggers when GPU context initialization fails in `tests/integration/test_fallback.rs`

### Implementation for User Story 2
* [X] T018 [US2] Implement GPU initialization checks and dynamic driver loading safety in `src/lib/repair/gpu.rs`
* [X] T019 [US2] Implement fallback warning emission to `stderr` and route execution to CPU remeshing in `src/lib/repair/voxel.rs`

---

## Phase 5: User Story 3 - Visual Progress and Performance Metrics (Priority: P3)

**Goal**: Update the progress bar to show GPU utilization and log performance duration.

**Independent Test**: Run repair with `--gpu` on TTY and check that progress bar displays `Voxel Remeshing [GPU]...` and final execution summary logs the processing duration.

### Tests for User Story 3 (TDD)
* [X] T020 [P] [US3] Create integration test verifying progress callbacks emit correct stage information during GPU remeshing in `tests/integration/test_gpu_progress.rs`

### Implementation for User Story 3
* [X] T021 [US3] Update progress callback updates to specify GPU execution stage in `src/lib/repair/voxel.rs`
* [X] T022 [US3] Add duration timers to GPU execution phase and log telemetry in `src/cli/runner.rs`

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Verification, documentation, and cleanup.

* [X] T023 Document `--gpu` and `--gpu-backend` options in `src/cli/main.rs` help messages
* [X] T024 Clean up GPU memory handles and test dynamic libraries unloading in `src/lib/repair/gpu.rs`
* [X] T025 Implement benchmark comparing CPU vs GPU remeshing duration on >500k triangle mesh to validate SC-001 (>=30% speedup) in `benches/gpu_remesh_bench.rs`
* [X] T026 Run validation scenarios in `specs/004-gpu-voxel-repair/quickstart.md` and verify all tests pass

---

## Dependencies & Execution Order

### Phase Dependencies

* **Setup (Phase 1)**: No dependencies - can start immediately.
* **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories.
* **User Stories (Phases 3+)**: All depend on Foundational phase completion.
  * User Story 1 (P1) is the MVP and must be completed first to provide the core GPU feature.
  * User Story 2 (P2) depends on User Story 1 components (GPU initialization checks).
  * User Story 3 (P3) depends on User Story 1 progress integration.
* **Polish (Phase 6)**: Depends on all user stories being complete.

### Parallel Opportunities

* Setup tasks T001 and T002 can run in parallel.
* Foundational test task T005 can be written before implementation; T006 and T007 can run once T003/T004/T005 are ready.
* TDD test tasks T008 and T009 can be written in parallel at the start of Phase 3.
* Shader/kernel implementation tasks T010 and T011 can be done in parallel.
* Fallback integration tests (T017) can be created in parallel with Phase 3 implementation.

---

## Parallel Example: User Story 1

```bash
# Developer A: Implement CUDA compute kernels
Task: "Implement CUDA compute kernel / PTX bundle for voxelization in src/lib/repair/gpu/cuda_kernels.ptx"

# Developer B: Implement Vulkan/WebGPU compute shaders
Task: "Implement Vulkan/WebGPU compute shader in WGSL in src/lib/repair/gpu/vulkan_kernels.wgsl"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup.
2. Complete Phase 2: Foundational.
3. Complete Phase 3: User Story 1 (MVP).
4. **STOP and VALIDATE**: Test GPU remeshing on an Nvidia system to verify success.

### Incremental Delivery

1. Complete Setup + Foundational.
2. Add User Story 1 → Test on CUDA system (MVP!).
3. Add User Story 2 → Validate fallback logic on CPU-only system.
4. Add User Story 3 → Verify progress bar outputs and duration logging.
5. Complete Phase 6: Polish and run final quickstart validation.
