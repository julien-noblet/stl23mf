# Design

## Context

The `stl23mf` application processes STL and 3MF files through a staged pipeline: loading, topological repair, optional simplification, and 3MF export. All stages currently execute single-threaded loops. While batch directory processing can process hundreds of files, the user constraint requires processing files strictly one-by-one. Concurrency must therefore be applied exclusively within the single-file pipeline.

## Goals / Non-Goals

**Goals:**
- Accelerate single-file mesh processing on multi-core CPUs by introducing Rayon data parallelism.
- Achieve 3x to 6x speedup on large mesh files (>1M triangles).
- Guarantee bit-exact or topologically equivalent, deterministic outputs identical to sequential runs.
- Maintain existing CLI behaviors, public APIs, and sequential directory batch semantics.

**Non-Goals:**
- Multi-file parallel processing during batch runs (directory items remain processed 1-by-1).
- Parallelization of the greedy QEM edge collapse loop (which dynamically mutates topology and would incur excessive synchronization or race conditions).
- Rewriting mesh representations to complex half-edge structures.

## Decisions

### 1. Concurrency Engine: Rayon
- **Choice**: Integrate `rayon = "1.10"`.
- **Rationale**: Rayon provides work-stealing parallelism with minimal overhead, integrating naturally with Rust iterators (`par_iter`, `par_chunks`, `par_sort_unstable_by_key`).
- **Alternative considered**: Manual `std::thread` pools or `crossbeam`. Rayon handles work-stealing dynamically and scales cleanly to varying core counts.

### 2. Binary STL Reader: Chunked Buffer Parsing
- **Choice**: Read binary STL records into a contiguous buffer (or memory map) and parse 50-byte facet slices concurrently using `par_chunks(CHUNK_SIZE * 50)`.
- **Rationale**: Binary STL facets are fixed 50 bytes (`[f32; 3]` normal, $3 \times `[f32; 3]`$ vertices, `u16` attribute). Slices are completely independent. Each worker converts its chunk to local vectors and concatenates into preallocated arrays.
- **Alternative considered**: Streaming `BufReader` with channels. Buffer chunking avoids IPC channel overhead and guarantees deterministic vertex order.

### 3. Duplicate Face Detection: Parallel Sort-Based Deduplication
- **Choice**: Replace `HashMap<(u32, u32, u32), ...>` with a parallel sort-based grouping:
  1. Generate `(canonical_tri_key, original_index, is_forward)`.
  2. Sort with `par_sort_unstable_by_key(...)`.
  3. Scan contiguous matching keys in parallel to flag duplicate or opposing faces for removal.
- **Rationale**: Hash maps for millions of elements incur severe memory fragmentation and lock contention. Parallel sort on contiguous vectors is cache-friendly and significantly faster.

### 4. Normal Unification: Parallel Reductions
- **Choice**:
  - `calculate_signed_volume`: Implement using `component.par_iter().map(...).sum::<f64>() / 6.0`.
  - Open component centroid & max-distance search: Use parallel sum and `par_iter().max_by(...)`.
  - Triangle vertex swapping: In-place `par_iter_mut()` swaps.
- **Rationale**: Pure mathematical reductions without shared mutable state.

### 5. 3MF Model XML Generation: Chunked String Buffering
- **Choice**: Partition `mesh.vertices` and `mesh.triangles` into chunks (e.g. 50,000 items), format each chunk into thread-local strings in parallel, and join them into the final model buffer.
- **Rationale**: Formatting millions of float coordinates in a single thread creates high CPU contention and repeated string reallocations.

## Risks / Trade-offs

- **[Risk] Thread pool overhead on very small meshes (< 10,000 triangles)**
  → *Mitigation*: Rayon's adaptive splitting avoids thread spawns for lightweight workloads. Where appropriate, minimum size thresholds bypass parallel overhead.

- **[Risk] Floating-point reduction ordering differences in signed volume**
  → *Mitigation*: Signed volume only checks sign (`vol < -1e-6`). Unless a mesh is degenerate and has volume near $10^{-6}$, floating point associativity does not change the sign.

- **[Risk] Memory usage spike during chunked 3MF XML generation**
  → *Mitigation*: Pre-allocate string capacities based on chunk sizes to prevent re-allocations.
