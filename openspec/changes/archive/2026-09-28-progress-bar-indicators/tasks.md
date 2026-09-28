# Tasks

## 1. CLI Arguments and Dependencies

- [x] 1.1 Add `indicatif = "0.17"` dependency to `Cargo.toml` and verify compilation with `cargo check`
- [x] 1.2 Add `--progress` flag and visible alias `--progression` to `Cli` struct in `src/cli.rs` and verify CLI argument parsing with unit tests in `src/cli.rs`

## 2. Progress Reporter Module

- [x] 2.1 Create `src/progress.rs` implementing `ProgressReporter` with `Silent`, `Single`, and `Batch` variants, detailed formatting templates (elapsed, ETA, rate, stage), and stage transition methods
- [x] 2.2 Implement prompt suspension support (`suspend`) and TTY auto-detection in `src/progress.rs` and verify with unit tests in `src/progress.rs`

## 3. Single-File Pipeline Integration

- [x] 3.1 Integrate `ProgressReporter` into single-file processing flow in `src/main.rs`, tracking file loading, repair stages, simplification, thumbnail rendering, and 3MF export
- [x] 3.2 Wrap interactive prompts (escalation, thumbnail generation) in `src/main.rs` with `progress.suspend()` and verify prompts render cleanly without corrupting the progress bar

## 4. Batch Directory Multi-Progress Integration

- [x] 4.1 Integrate stacked multi-progress bars (`MultiProgress`) into `src/batch.rs`, tracking global batch progress (files completed, elapsed, ETA, files/sec) and current active file stage
- [x] 4.2 Wrap batch interactive prompts (overwrite confirmation, per-file repair escalation) with `progress.suspend()` and verify execution in batch mode

## 5. Verification and Integration Tests

- [x] 5.1 Add integration tests in `tests/cli_tests.rs` covering `--progress` and `--progression` flags, non-TTY redirection suppression, and exit status
- [x] 5.2 Run full regression test suite with `cargo test` and verify all tests pass cleanly
