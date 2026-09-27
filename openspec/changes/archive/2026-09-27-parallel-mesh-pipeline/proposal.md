# Proposal

## Why

Processing massive 3D mesh files (e.g. hundreds of megabytes with millions of triangles) currently incurs substantial execution time due to purely sequential loops in STL parsing, geometric repair, normal calculations, and 3MF serialization. Paralleling these operations within single-file workflows using multi-threaded data parallelism dramatically improves throughput without introducing concurrency issues in directory batch processing.

## What Changes

- Add `rayon` as a project dependency for CPU-bound data parallelism.
- **Binary STL Parsing**: Parallelize binary STL facet record parsing using Rayon chunking over memory buffers, preserving deterministic facet ordering.
- **Mesh Repair Topology Cleanup**:
  - Parallelize degenerate triangle detection and filtering.
  - Implement parallel sort-based grouping for duplicate face and opposing face detection (`remove_duplicate_faces`) instead of single-threaded hash tables.
  - Parallelize triangle index remapping during vertex welding and compaction.
- **Normal Unification**:
  - Parallelize signed volume reduction over component triangles.
  - Parallelize centroid reduction and furthest-vertex search for open surface orientation tests.
  - Parallelize in-place triangle winding flips.
- **QEM Simplification Preparation**:
  - Parallelize triangle plane equation calculations, normal derivations, and initial `SymMat` quadric construction.
  - Parallelize initial edge collapse candidate evaluation.
- **3MF Serialization**:
  - Parallelize XML buffer generation across chunks of vertices and triangles.
- **Single-file Isolation**: Guarantee batch directory processing continues to process files strictly sequentially (one at a time), isolating parallel execution entirely within the single-file lifecycle.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `stl-import`: Add multi-threaded parsing requirements for binary STL files guaranteeing deterministic ordering and identical output mesh topology.
- `mesh-repair`: Add parallel execution requirements for topological cleanup, vertex remapping, and normal calculations while guaranteeing deterministic output.

## Impact

- **Dependencies**: Adds `rayon = "1.10"` to `Cargo.toml`.
- **Performance**: Anticipated 3x to 6x speedup on large mesh files (>1M triangles) during load, repair, and export stages.
- **Compatibility**: No breaking changes to CLI arguments, output file format, or public API signatures. Output meshes remain strictly deterministic and identical to sequential execution.
