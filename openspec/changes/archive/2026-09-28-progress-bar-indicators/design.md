# Design

## Context

`stl23mf` processes 3D files (STL/3MF) through multi-pass repair pipelines, mesh decimation, thumbnail rendering, and 3MF packaging. Currently, execution progress is reported via standard logs or `-v` verbose flags. When handling large meshes or batch directories with hundreds of files, users lack visual feedback on elapsed time, estimated time to completion (ETA), files-per-second throughput, and the active processing stage.

See `proposal.md` for motivation and `specs/cli-convert/spec.md` for requirements.

## Goals / Non-Goals

**Goals:**
- Provide dynamic, detailed progress bars via `--progress` (and visible alias `--progression`).
- In single-file mode: render a stage progress bar displaying elapsed time, remaining ETA, stage counter, and current activity description.
- In batch mode: render stacked multi-progress bars with `indicatif::MultiProgress` (global directory progress + active task stage).
- Seamlessly coordinate with interactive terminal prompts (`suspend`) without screen tearing or duplicated lines.
- Suppress progress bar output in non-TTY environments (pipes, file redirects).

**Non-Goals:**
- Fine-grained per-triangle or per-vertex progress loops (to avoid CPU cache thrashing and I/O overhead on large models).
- Interactive GUI or web-based progress visualization.
- Replacing cumulative verbosity logging (`-v`, `-vv`).

## Decisions

### Decision 1: Crate Selection (`indicatif`)
- **Choice**: Use `indicatif = "0.17"`.
- **Rationale**: `indicatif` is the industry standard for Rust CLI progress bars, offering native support for `MultiProgress`, elapsed time formatting, ETA prediction, rate calculation (`per_sec`), custom templates, and terminal suspension (`suspend`).
- **Alternatives Considered**:
  - `pbr`: Outdated and unmaintained.
  - Custom ANSI cursor handling: Reinventing wheel, high maintenance, prone to multi-platform edge cases.

### Decision 2: Progress Reporter Architecture (`progress.rs`)
- **Choice**: Introduce a unified `ProgressReporter` enum:
  ```rust
  pub enum ProgressReporter {
      Silent,
      Single(ProgressBar),
      Batch {
          global: ProgressBar,
          task: ProgressBar,
          multi: MultiProgress,
      },
  }
  ```
- **Rationale**:
  - Encapsulates single-file vs. batch mode logic.
  - Can be passed by reference or cloned into the conversion pipeline (`process_file`, `batch_convert`).
  - Provides a clean `.suspend(|| ...)` helper that works regardless of whether progress bars are active or silent.

### Decision 3: Progress Bar Styling and Templates
- **Global Batch Bar Template**:
  ```text
  [{elapsed_precise}] [{bar:30.cyan/blue}] {pos}/{len} files ({percent}%) [ETA: {eta_precise}, {per_sec}]
  ```
- **Active Task Stage Template**:
  ```text
  -> [{bar:20.yellow/dim}] [{pos}/{len}] {msg}
  ```
- **Stages Tracked per File**:
  1. Reading input mesh file
  2. Mesh repair passes (welding, degenerate removal, capping, normal alignment)
  3. Escalation / Simplification passes (if required)
  4. Thumbnail rendering (if enabled)
  5. Writing output 3MF package

### Decision 4: Interactive Prompt Coordination
- **Choice**: Wrap all user prompts (`prompt_user_yes_no`, repair escalation prompts, thumbnail prompts) with `progress.suspend(|| { ... })`.
- **Rationale**: `indicatif`'s `suspend` temporarily moves the cursor up, erases the active progress bars from the terminal screen, prints the user prompt and reads stdin, then re-draws the progress bars cleanly beneath the interaction history.

## Risks / Trade-offs

- **[Risk]** Terminal flickering or garbled output if logs are emitted while progress bars are spinning.
  - **Mitigation**: Route diagnostic logs through `progress.println(...)` or ensure logging only happens when progress bars are paused or finished.
- **[Risk]** Performance degradation during fast batch iterations on small meshes.
  - **Mitigation**: Update intervals throttled by `indicatif` (default ~10-20 Hz tick rate); stage transitions are coarse-grained (at function entry/exit).
- **[Risk]** Piped or redirected stdout corrupted with ANSI escape codes.
  - **Mitigation**: Check `std::io::stdout().is_terminal()` in `ProgressReporter::new()`. If false, automatically fallback to `ProgressReporter::Silent`.
