# Tasks: Explicit Ultra Manual Repair

## 1. Repair Pipeline Escalation Boundaries

- [x] 1.1 Update `RepairLevel::next_level()` in `src/repair/mod.rs` so that `RepairLevel::Extra` returns `None` and update unit tests to verify `Extra` is the terminal level in the ladder.
- [x] 1.2 Verify `RepairPipeline::escalate_to_ultra` and `RepairLevel::Ultra` remain fully functional when explicitly requested via `--repair ultra`.

## 2. Single-File and Batch CLI Escalation Loops

- [x] 2.1 Update the interactive escalation loop in `src/main.rs` so that it terminates at `extra`, proposes simplification at `extra`, never prompts for `ultra`, and displays an informative diagnostic note about manual `--repair ultra` if residual defects remain.
- [x] 2.2 Update the batch escalation loop in `src/batch.rs` to terminate at `extra`, adjust batch prompt messages, and verify `--auto-heal` stops at `extra`.

## 3. Automated Tests & End-to-End Verification

- [x] 3.1 Add CLI integration tests verifying that `--auto-heal` and interactive prompts on broken non-manifold meshes do not escalate to `ultra`.
- [x] 3.2 Run the entire test suite (`cargo test`) to ensure zero regressions across CLI and repair unit tests.
