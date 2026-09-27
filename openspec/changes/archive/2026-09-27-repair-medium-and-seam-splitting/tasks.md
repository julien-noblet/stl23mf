# Tasks: Repair Medium and Seam Splitting

## 1. Topological Repair Algorithms

- [x] 1.1 Implement `prune_orphan_islands` in `src/repair/cleanup.rs` to detect connected components and discard components with facet count $\le \text{min\_faces}$, and verify with unit tests covering isolated triangles and valid multi-part models.
- [x] 1.2 Implement `split_tangent_seams` in `src/repair/cleanup.rs` to identify degree-4 edges with balanced `(2 fwd, 2 bwd)` winding, duplicate vertices, and remap incident faces into two 2-manifold edges, and verify with unit tests covering touching cubes and multi-sheet seams.

## 2. Pipeline Integration and Simplification Decoupling

- [x] 2.1 Add `RepairLevel::Medium` enum variant, string parsing, and report fields (`islands_removed`, `seams_split`) in `src/repair/mod.rs`, and verify with unit tests for repair level parsing.
- [x] 2.2 Refactor `RepairPipeline::apply` in `src/repair/mod.rs` to wire up the `medium` pass (light pass + island pruning + seam splitting) and remove automatic fallback simplification from `max` (simplification only executes when `simplify_options.is_some()`).
- [x] 2.3 Implement boundary and non-manifold vertex locking in `src/repair/simplify.rs` to prevent edge collapses incident to seam or boundary vertices, and verify with unit tests.

## 3. CLI and Batch Interface

- [x] 3.1 Update CLI parser in `src/main.rs` and `src/batch.rs` to accept `medium` in `--repair` and add `--min-island-faces` (default 4), and verify via `--help` output and CLI unit tests.
- [x] 3.2 Verify `--simplify` defaults to `extra-high` when specified without arguments.

## 4. End-to-End Verification

- [x] 4.1 Run full project test suite (`cargo test`) to verify all existing and new unit/integration tests pass without regression.
- [x] 4.2 Process `Forearm.stl` using `stl23mf Forearm.stl --repair medium -f` and verify with `prusa-slicer --info Forearm.3mf` that the output is manifold with 0 open edges.
