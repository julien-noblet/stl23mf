# Research Report: Voxel Repair Progress Bar

## 1. Progress Reporting in Rust Crate Library API

### Decision
Define a technology-agnostic progress reporting trait and callback mechanism in the core library under `src/lib/repair/progress.rs`. Pass the callback to the voxel remeshing function `repair_voxel_with_mode` as an optional parameter (`Option<ProgressCallback>`).

```rust
#[derive(Debug, Clone, serde::Serialize)]
pub struct VoxelProgress {
    pub stage: String,
    pub current_chunk: Option<usize>,
    pub total_chunks: Option<usize>,
    pub progress: f32,
}

pub type ProgressCallback = std::sync::Arc<dyn Fn(VoxelProgress) + Send + Sync>;
```

### Rationale
- **Library-First Principle**: Keeps the core library decoupled from terminal rendering libraries like `indicatif`. The library only emits abstract progress state events.
- **Thread Safety**: Wrapping the callback in `Arc` and requiring `Send + Sync` ensures it can be executed safely across multiple Rayon worker threads if the voxel remeshing or chunk processing runs in parallel.
- **YAGNI**: Simple type definitions instead of a complex state machine are sufficient to track and report progress.

### Alternatives Considered
- **Direct CLI logging inside voxel.rs**: Rejected. Violates the Library-First principle and makes it impossible for other library consumers to customize or capture progress output.
- **Using a channel (e.g. crossbeam or std::sync::mpsc)**: Rejected as overly complex since we do not need asynchronous progress event queuing; a synchronous thread-safe callback is simple and low-overhead.

---

## 2. CLI Progress Rendering and TTY Detection

### Decision
In the CLI (`src/cli/runner.rs`), instantiate the progress reporter depending on the configured log format and terminal environment:
1. **JSON Format (`--log-format json`)**: Convert the `VoxelProgress` state to JSON and write to `stdout`/`stderr` using the existing JSON logging framework.
2. **Standard Text (TTY)**: Use `indicatif::ProgressBar` configured to write to `stderr` with a clean styling layout:
   `{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}% ({msg})`
3. **Standard Text (Non-TTY)**: Suppress the interactive bar and instead log milestones using `log::info!` or simple stderr text streams to prevent corrupting output or filling files with ANSI control characters.

Detect TTY status using Rust's standard library `std::io::stderr().is_terminal()` (from standard library `std::io::IsTerminal` trait, stable since Rust 1.70.0).

### Rationale
- `indicatif` is already present in `Cargo.toml`.
- Writing exclusively to `stderr` is crucial because `stdout` might be used for printing file paths or redirects.
- TTY checks ensure visual animations only show up where they are supported.

### Alternatives Considered
- **Custom ANSI progress bar rendering**: Rejected because `indicatif` is already in the dependency tree, robust, and handles terminal resizing and non-TTY degradation automatically.

---

## 3. JSON Progress Integration

### Decision
When `--log-format json` is active, each progress callback invocation writes a single JSON line to `stderr` containing the serialized `VoxelProgress` under a structured schema:

```json
{"event":"voxel_progress","data":{"stage":"Remeshing chunk 1/5","current_chunk":1,"total_chunks":5,"progress":0.2}}
```

### Rationale
- Provides a clean, parseable output stream for web UIs or parent processes wrapping the CLI tool.
- Maintains consistency with other structured log events in the application.

### Alternatives Considered
- **Disable progress logging in JSON mode completely**: Rejected because automated wrappers benefit greatly from knowing the progress of slow voxel repairs.
