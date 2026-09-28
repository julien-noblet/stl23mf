# Proposal

## Why

During long mesh processing operations—such as reading large binary or ASCII STL files, multi-stage repair pipelines, decimation, thumbnail rendering, and batch conversion across large directories—users currently rely on text logs or verbosity flags (`-v`) without visual indication of elapsed time, completion percentages, or remaining estimated time (ETA).

Providing real-time progress indicators via `--progress` (with `--progression` as a visible alias) gives users immediate visual feedback on the current processing stage and overall batch progress while cleanly accommodating interactive terminal prompts.

## What Changes

- Add `--progress` CLI flag with `--progression` as a visible alias (optional, disabled by default).
- For single-file conversion: display a dynamic progress bar tracking pipeline stages (file reading, mesh repair passes, simplification, thumbnail rendering, and 3MF writing) with detailed metrics (elapsed time, ETA, stage name, percentage).
- For directory batch processing: display a stacked multi-progress view using `indicatif::MultiProgress`:
  - A global progress bar tracking processed files count, percentage, elapsed time, ETA, and processing speed (files/sec).
  - A task progress bar tracking the current file's stage and percentage.
- Ensure terminal suspension (`suspend`) around interactive user prompts (`[y/N]` confirmations, escalation prompts, thumbnail prompts) to prevent prompt and progress bar visual corruption.
- Automatically handle non-TTY environments (redirects, pipes) cleanly without emitting ANSI escape codes.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `cli-convert`: Add requirement for progress bar indicators (`--progress` / `--progression`) for single-file conversion and multi-bar directory batch processing with detailed metrics and interactive prompt suspension.

## Impact

- **Dependencies**: Add `indicatif = "0.17"` to `Cargo.toml`.
- **CLI Interface**: New CLI flag `--progress` and alias `--progression` in `src/cli.rs`.
- **Internal Pipeline**: Integration of progress reporters across `src/main.rs`, `src/batch.rs`, and processing pipelines, with support for prompt suspension during interactive questions.
