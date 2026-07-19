# Feature Specification: Voxel Repair Progress Bar (stl23mf)

**Feature Branch**: `003-voxel-repair-progress`

**Created**: 2026-07-19

**Status**: Draft

**Input**: User description: "Ajoutes une barre de progression lors des réparation par voxel"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Chunked Voxel Repair Progress (Priority: P1)

As a 3D printing operator processing a large, complex STL file in low-memory mode, I want to see an incremental progress bar showing which chunk is being processed, so that I know the repair is actively running and can estimate when it will complete.

**Why this priority**: Crucial for user feedback on long-running voxel operations, preventing the user from assuming the application has hung or crashed.

**Independent Test**: Run a voxel repair in low-memory mode where the mesh is split into multiple chunks, and verify that the progress bar updates incrementally with each chunk (e.g., "Chunk 2/5 [████░░░░] 40%").

**Acceptance Scenarios**:

1. **Given** a mesh that is split into 5 spatial chunks for voxel repair, **When** I run the conversion, **Then** the terminal shows a progress bar that increments from 0% to 100% in 20% steps as each chunk is successfully remeshed.
2. **Given** a chunked repair in progress, **When** a chunk remesh completes, **Then** the progress bar refreshes on the same line without scrolling the terminal.

---

### User Story 2 - Global Voxel Repair Progress (Priority: P2)

As a designer remeshing a model globally, I want to see which stage of the voxelization process is running (e.g., initializing, remeshing, hole filling, final verification), so that I understand what phase the repair is in.

**Why this priority**: Provides transparency for single-pass global remeshing where the entire model is processed in one step.

**Independent Test**: Run a global voxel repair and verify that the progress indicator displays the active processing stage (e.g., "Voxel Remeshing...", "Filling Holes...").

**Acceptance Scenarios**:

1. **Given** a global voxel repair run, **When** the repair starts, **Then** the progress indicator displays the stage "Voxel Remeshing..." with a spinner or active progress mark.
2. **Given** global remeshing is complete, **When** the post-voxel hole filling step runs, **Then** the progress display updates to show "Boundary Hole Filling...".

---

### User Story 3 - Non-TTY and Pipeline Redirection (Priority: P3)

As a system engineer running the converter in an automated pipeline or redirecting output to a log file, I want the progress bar to degrade gracefully (or output structured JSON updates if in JSON mode) without injecting raw ANSI escape characters into files or logs.

**Why this priority**: Avoids corrupting output streams, logs, or downstream automated parsing tools.

**Independent Test**: Run a voxel repair with output redirected to a file, and verify no control characters/escape sequences are printed. Alternatively, run with `--log-format json` and verify progress is outputted as structured JSON log entries.

**Acceptance Scenarios**:

1. **Given** a non-interactive shell (no TTY), **When** voxel repair runs, **Then** the visual/animated progress bar is disabled, and simple text updates are logged at significant progress milestones (e.g. 25%, 50%, 75%, 100%) or suppressed depending on verbosity.
2. **Given** the `--log-format json` flag is set, **When** voxel repair runs, **Then** the progress updates are emitted as structured JSON log messages (e.g., `{"level":"info","progress":0.4,"chunk":2,"total_chunks":5}`) instead of a visual console bar.

---

### Edge Cases

- **Operation is extremely fast**: If voxel repair completes in under 100 milliseconds, the progress bar should clean up immediately or not flicker, transitioning directly to the success message.
- **Repair failure or abort**: If voxel remeshing fails mid-operation or the user terminates with Ctrl+C, the progress bar line must be cleaned up, and the error must be logged clearly on a new line.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST display progress feedback during voxel-based repair operations.
- **FR-002**: For chunked voxel repair, the system MUST show incremental progress indicating the active chunk index and the total number of chunks (e.g., "Chunk 2/5").
- **FR-003**: For global (non-chunked) voxel repair, the system MUST display the active phase of the repair process (e.g., "Remeshing", "Hole Filling").
- **FR-004**: The progress display MUST write exclusively to `stderr` to prevent corrupting `stdout` when mesh data is piped.
- **FR-005**: The system MUST detect if `stderr` is a TTY. If it is not a TTY, the interactive progress bar containing ANSI cursor movement codes MUST be disabled.
- **FR-006**: When `--log-format json` is enabled, the system MUST NOT print the visual progress bar, and instead MUST emit structured JSON logs representing progress changes at appropriate intervals.

### Key Entities

- **Voxel Progress State**: A data structure tracking the total tasks/chunks, completed tasks/chunks, current operational stage, and elapsed time.
- **Progress Renderer**: The terminal-aware output component that formats and prints the state to `stderr` or formats JSON output.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The progress bar updates exclusively on `stderr` and does not write any characters to `stdout`.
- **SC-002**: The execution overhead added by rendering the progress bar MUST be less than 1% of the total repair operation time.
- **SC-003**: In JSON logging mode (`--log-format json`), progress update logs contain the keys `progress` (a float between 0.0 and 1.0) and `stage` or `chunk_index`.
- **SC-004**: The progress bar completely fills to 100% upon successful completion and is cleared or finalized upon exit.

## Assumptions

- **A-001**: The voxel repair process is the only phase of the application that requires a live progress bar for v1. Other fast repairs (such as planar hole filling alone) do not need visual progress bars.
- **A-002**: The terminal width is assumed to be at least 80 characters; progress bar layouts must fit within this limit to prevent wrapping lines.
