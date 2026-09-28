# Tasks

## 1. CLI Options and Configuration

- [x] 1.1 Add `--simplify-planar` and `--planar-angle` (defaulting to 0.5) to `Cli` in `src/cli.rs`, and verify via unit tests in `src/cli.rs`
- [x] 1.2 Add `planar_simplification` options to `RepairPipeline` and wire CLI arguments in `src/main.rs`, verifying initialization in pipeline tests

## 2. Coplanar Clustering and Planar Decimation Engine

- [x] 2.1 Implement coplanar facet clustering based on normal angular deviation threshold in `src/repair/simplify.rs` (or `src/repair/planar.rs`), and verify with unit tests on coplanar and angled facet pairs
- [x] 2.2 Implement boundary edge identification for coplanar clusters, ensuring non-coplanar feature edges and open mesh boundaries are strictly frozen
- [x] 2.3 Implement interior vertex removal and 2D ear-clipping retriangulation for coplanar clusters, recording simplified triangle counts in `RepairReport`
- [x] 2.4 Write unit tests verifying that planar decimation on a subdivided plane eliminates internal vertices while preserving boundary vertex positions and edge connectivity

## 3. Early Pipeline Integration and Progress Reporting

- [x] 3.1 Reorganize `RepairPipeline::apply` in `src/repair/mod.rs` to execute early simplification (planar and QEM) immediately following vertex welding and degenerate face removal, before hole capping and seam splitting passes
- [x] 3.2 Update `src/main.rs` to print repair and simplification metrics via `progress.println` so decimation statistics are displayed even when `--progress` is active
- [x] 3.3 Add an end-to-end integration test in `tests/cli_tests.rs` running `stl23mf` with `--simplify-planar`, `--progress`, and `--repair max`, verifying reduced triangle count and correct terminal reporting
