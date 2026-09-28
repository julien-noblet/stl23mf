# Tasks

## 1. Topological Scoring and Comparison

- [x] 1.1 Implement `penalty_score(&self) -> usize` and `is_strictly_better(&self, other: &Self, self_tier: u8, other_tier: u8) -> bool` on `MeshHealth` in `src/repair/diagnostics.rs` and verify with unit tests
- [x] 1.2 Implement tier/rank helper on `RepairLevel` in `src/repair/mod.rs` and verify ordering with unit tests

## 2. Ultra Profile Cascading Execution

- [x] 2.1 Update `RepairPipeline::apply` for `RepairLevel::Ultra` in `src/repair/mod.rs` to execute `max` repair first, retain `max` if watertight, and rollback to `max` if voxelization degrades the topological score
- [x] 2.2 Add unit and integration tests in `src/repair/mod.rs` and `tests/` verifying `ultra` cascading and rollback behavior

## 3. Escalation Candidate Retention and Rollback

- [x] 3.1 Implement candidate tracking and rollback in single-file escalation loop in `src/main.rs`, ensuring the best candidate is written and logging rollback notices
- [x] 3.2 Implement candidate tracking and rollback in directory batch processing in `src/batch.rs`, ensuring batch items reflect the optimal candidate
- [x] 3.3 Add integration tests in `tests/cli_tests.rs` and `tests/integration_repair.rs` verifying that escalation retains earlier superior repair tiers when higher levels or simplification degrade topology
