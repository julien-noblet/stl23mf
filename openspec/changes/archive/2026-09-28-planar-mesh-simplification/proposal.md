# Proposal

## Why

Dense CAD STL models frequently contain large planar surfaces tessellated into tens of thousands of redundant coplanar triangles. The current simplification implementation relies exclusively on Quadric Error Metrics (QEM) edge collapse, which runs late in the pipeline (after heavy repair passes) and contracts edges in ways that can displace vertices or risk rounding off sharp geometric features. Furthermore, when `--progress` is enabled, the CLI completely suppresses the repair and decimation summary report, making simplification appear unapplied.

Users need a dedicated, safe planar decimation mode that simplifies strictly coplanar facet clusters early in the conversion pipeline without collapsing feature or boundary edges, preserving all silhouettes and sharp edges while dramatically accelerating subsequent repair steps.

## What Changes

- Add `--simplify-planar` CLI flag to enable planar (coplanar facet) decimation.
- Add `--planar-angle <DEGREES>` CLI option (defaulting to `0.5` degrees) to specify the maximum normal deviation between adjacent triangles considered coplanar.
- Implement planar decimation algorithm:
  - Cluster adjacent faces whose face normal angle difference is within `--planar-angle`.
  - Strictly freeze all region boundary edges and vertices (silhouette edges, holes, and sharp feature edges shared with non-coplanar faces) so they are never moved or collapsed.
  - Delete interior vertices within planar clusters and retriangulate the planar boundaries (using 2D ear clipping on the cluster's plane).
- Order planar decimation early in the conversion pipeline (immediately after initial vertex welding and degenerate face removal, before hole capping and non-manifold decoupling).
- Ensure simplification metrics and repair reports are displayed or logged in single-file mode even when `--progress` is enabled.

## Capabilities

### New Capabilities
*(None)*

### Modified Capabilities
- `cli-convert`: Add `--simplify-planar` and `--planar-angle <DEGREES>` CLI options, and ensure repair/simplification metrics are reported when `--progress` is active.
- `mesh-simplification`: Add requirements for planar decimation without edge collapse on feature boundaries, coplanar face clustering by normal angle tolerance, and early-pipeline execution.

## Impact

- CLI: New flags `--simplify-planar` and `--planar-angle` in `src/cli.rs`.
- Pipeline & Repair: `RepairPipeline` in `src/repair/mod.rs` and `src/main.rs` updated to execute planar simplification early.
- Simplification: New planar decimation routines in `src/repair/simplify.rs` (or a dedicated `planar.rs` submodule).
- Reporting: Progress reporter in `src/main.rs` adjusted to output simplification results without interfering with indicatif progress bars.
