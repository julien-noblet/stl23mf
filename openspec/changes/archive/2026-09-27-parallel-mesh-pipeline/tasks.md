# Tasks

## 1. Dependencies and Setup

- [x] 1.1 Add `rayon = "1.10"` to `Cargo.toml` and verify compilation with `cargo check`

## 2. Binary STL Reader Parallelization

- [x] 2.1 Implement chunk-based parallel parsing in `src/io/stl.rs` (`read_binary_stl`) using Rayon buffer slicing and verify unit tests in `src/io/stl.rs` and `tests/integration_convert.rs` pass
- [x] 2.2 Add unit test in `src/io/stl.rs` verifying that parallel parsing produces identical vertex and triangle order to sequential parsing

## 3. Mesh Repair Pipeline Data Parallelism

- [x] 3.1 Parallelize vertex remapping in `src/repair/welding.rs` (`weld_vertices` and `compact_vertices`) using `par_iter_mut` and verify existing welding tests pass
- [x] 3.2 Parallelize degenerate face removal in `src/repair/cleanup.rs` (`remove_degenerate_faces`) using parallel filtering and verify degenerate cleanup tests pass
- [x] 3.3 Replace `HashMap` in `src/repair/cleanup.rs` (`remove_duplicate_faces`) with parallel sort-based grouping (`par_sort_unstable_by_key`) and verify duplicate and opposing face removal tests pass
- [x] 3.4 Parallelize signed volume calculation and open-surface centroid/distance searches in `src/repair/normals.rs` (`unify_normals`) using parallel reductions and verify normal unification tests pass

## 4. QEM Simplification and 3MF Serialization Optimization

- [x] 4.1 Parallelize initial plane equation, normal vector, and quadric matrix setup in `src/repair/simplify.rs` (`simplify_mesh`) and verify simplification tests pass
- [x] 4.2 Parallelize 3MF model XML string generation in `src/io/threemf.rs` (`generate_model_xml`) using chunked buffers and verify 3MF roundtrip tests pass

## 5. Verification and Integration

- [x] 5.1 Run full test suite (`cargo test`) to ensure 100% compatibility across all unit and integration tests
- [x] 5.2 Verify that batch directory processing (`tests/integration_batch_processing.rs`) processes files sequentially without inter-file concurrency
