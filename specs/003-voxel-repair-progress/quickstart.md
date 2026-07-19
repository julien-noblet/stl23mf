# Quickstart Validation Guide: Voxel Repair Progress Bar

This guide provides step-by-step commands to validate that the voxel repair progress bar updates correctly and respects output formats and redirections.

---

## 1. Prerequisites

Ensure you are in the workspace root and have Rust installed:
```bash
cargo --version
```

Verify that the `003-voxel-repair-progress` branch is active:
```bash
git branch --show-current
```

---

## 2. Validation Scenarios

### Scenario A: Visual Progress Bar in Chunked Voxel Mode
Verify that an interactive progress bar is displayed when running chunked voxel repairs in a standard terminal.

1. **Run a low-memory voxel repair on a large mesh**:
   Use a reference STL mesh (e.g., a large model with $>1,000,000$ triangles) and limit the memory budget to force chunked processing:
   ```bash
   cargo run --bin stl23mf -- --low-memory --max-ram 512M --paranoid large_input.stl -o ./output/
   ```
2. **Expected Terminal Behavior**:
   A visual progress bar should render in the terminal on `stderr`:
   ```text
   Voxel chunked repair: 1200000 triangles split into 4 chunks
   ● [00:00:05] [██████████░░░░░░░░░░░░░░░░░░░░░░░░░░░] 25% (Remeshing chunk 1/4)
   ```
   The bar must update in place on a single terminal line without producing spam or scrolling the terminal.

---

### Scenario B: JSON Logging Mode Progress
Verify that progress updates are emitted as structured JSON log entries when the JSON format is requested.

1. **Run the same conversion with JSON logging enabled**:
   ```bash
   cargo run --bin stl23mf -- --log-format json --low-memory --max-ram 512M --paranoid large_input.stl -o ./output/
   ```
2. **Expected Output**:
   The output on stdout/stderr should contain structured JSON lines corresponding to `voxel_progress` events:
   ```json
   {"timestamp":"2026-07-19T11:10:00.123456789Z","level":"INFO","event":"voxel_progress","data":{"stage":"Remeshing chunk 1/4","current_chunk":1,"total_chunks":4,"progress":0.25}}
   {"timestamp":"2026-07-19T11:10:02.456789012Z","level":"INFO","event":"voxel_progress","data":{"stage":"Remeshing chunk 2/4","current_chunk":2,"total_chunks":4,"progress":0.50}}
   ```
   No visual bar or escape characters should be generated.

---

### Scenario C: Graceful Degradation in Non-TTY
Verify that when output is redirected (non-interactive shell), no terminal control codes are printed.

1. **Redirect stderr to a log file**:
   ```bash
   cargo run --bin stl23mf -- --low-memory --max-ram 512M --paranoid large_input.stl -o ./output/ 2> stderr.log
   ```
2. **Expected Outcome**:
   Open `stderr.log` and verify it contains plain text log messages only (or is empty except for standard logging) and does not contain ANSI escape sequences (such as `\x1b[2K` or `\r`).
