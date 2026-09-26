# Design

## Context

`stl23mf` currently provides CLI and library capabilities for converting individual STL/3MF files and running a repair pipeline (welding, normal unification, degenerate removal). The CLI entry point in `src/main.rs` directly handles input path resolution and conversion. To support directory batch processing, we introduce modular batch orchestration, directory traversal, file categorization, overwrite safety, and tabular reporting.

## Goals / Non-Goals

**Goals:**
- Detect directory inputs automatically without requiring separate flags.
- Recursively scan directories without following symlinks (`follow_links = false`).
- Recreate relative subfolder hierarchy in the destination folder when `--output` is provided.
- Copy unhandled non-3D files when `--output` is specified; leave them untouched when in-place.
- Enforce overwrite protection: prompt `[y/N]` before overwriting existing destination files, bypassable with `--force` / `-f`.
- Format a summary table detailing relative paths, detected file types, actions taken, file sizes (before and after), and repair statistics.
- Maintain fault tolerance: continue processing remaining files if one fails, recording the error in the summary table.

**Non-Goals:**
- Multi-threaded / parallel processing across files (batch execution remains sequential for deterministic stdout, interactive prompts, and bounded memory).
- File watcher / daemon mode.
- Modification or filtering of non-3D files (unhandled files are copied verbatim).

## Decisions

### 1. Directory Traversal via `walkdir`
- **Choice**: Use the `walkdir` crate with `.follow_links(false)`.
- **Rationale**: `walkdir` is the standard, well-tested Rust crate for cross-platform recursive directory traversal. Disabling link traversal natively prevents infinite loops from cyclic symlinks and guarantees safe discovery of relative paths.
- **Alternatives considered**: Manual recursion with `std::fs::read_dir`. More prone to edge cases, symlink loop bugs, and complex relative path math.

### 2. Table Formatting via `comfy-table`
- **Choice**: Use `comfy-table` for terminal summary tables.
- **Rationale**: Generates clean, responsive ASCII/Unicode tables adapted to terminal width with aligned headers and cells.
- **Alternatives considered**: Hand-rolled `println!` alignment. Harder to maintain as column widths fluctuate, especially with varying file path lengths and repair metric strings.

### 3. Separation of Batch Processing Logic
- **Choice**: Implement batch coordination in a dedicated module (`src/batch.rs`) exposed to `src/main.rs`.
- **Structure**:
  - `BatchProcessor`: Orchestrates discovery, target path resolution, overwrite confirmation, execution, and report collection.
  - `BatchItemReport`: Captures per-file metadata (relative path, file type, status, source size, target size, repair report, error message).
  - `BatchSummary`: Aggregates item reports and formats the final console table and summary statistics.

### 4. Overwrite Prompt & Force Flag
- **Choice**: When a target file already exists on disk:
  - If `--force` / `-f` is set: automatically overwrite.
  - Otherwise: prompt user via `stdin` (`"Overwrite <path>? [y/N]: "`). If answered anything other than `y` or `yes` (case-insensitive), skip the file and record status as `Skipped`.

### 5. File Size Formatting
- **Choice**: Format file sizes in human-readable units (B, KB, MB) for both source and target files in the summary table.

## Risks / Trade-offs

- **[Risk: Large directories causing high memory consumption]**  
  → *Mitigation*: Mesh geometry and buffers are processed and freed per file; only lightweight report metadata (`BatchItemReport`) is retained for the final summary.
- **[Risk: Stdin blocked in non-interactive / CI environments when target exists without `--force`]**  
  → *Mitigation*: Default to 'No' (skip) if stdin reaches EOF without confirmation, preventing infinite hanging in headless scripts.
- **[Risk: Output directory located inside input directory causing infinite generation]**  
  → *Mitigation*: Filter out entries located within the canonical output path if the output folder is placed inside the input hierarchy.
