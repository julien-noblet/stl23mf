# Quickstart Validation Guide: GPU-Accelerated Voxel Repair

This guide outlines the validation scenarios to confirm the correctness, performance, and robustness of the GPU-accelerated voxel repair feature.

---

## Prerequisites

1. **Host Environment**: Linux with an Nvidia GPU.
2. **Drivers**: Nvidia proprietary driver installed and functional (`nvidia-smi` successfully returns GPU details).
3. **Runtime Libraries**: CUDA runtime library (`libcudart.so`) or Vulkan SDK components must be dynamically loadable by the runtime linker.

---

## Validation Scenarios

### Scenario 1: GPU-Accelerated Remeshing (Success Path)

Validate that invoking `--gpu` executes repair using GPU acceleration and produces a correct repaired mesh.

1. **Execution**:
   ```bash
   cargo run --release --bin stl23mf -- --gpu input_with_holes.stl output.3mf
   ```
2. **Expected Outcome**:
   * The console output prints:
     ```text
     Voxel Remeshing [GPU]...
     ```
   * The output mesh `output.3mf` is created.
   * Running analysis on the output mesh reports `0` naked/open edges.

---

### Scenario 2: Out of Memory (OOM) Termination

Validate that when GPU memory limits are exceeded (or forced via extremely high resolution), the application terminates cleanly without hanging or crashing.

1. **Execution** (Forcing high resolution/low VRAM budget):
   ```bash
   cargo run --release --bin stl23mf -- --gpu --voxel-resolution 0.01 large_mesh.stl output.3mf
   ```
2. **Expected Outcome**:
   * The application halts immediately.
   * `stderr` prints a clear message containing:
     ```text
     Error: VRAM Out-of-Memory
     ```
   * The program exits with status code `1`.
   * No `output.3mf` file is generated.

---

### Scenario 3: Graceful CPU Fallback

Validate that the application safely handles environments where GPU drivers or hardware are missing, falling back to CPU voxel repair instead of crashing.

1. **Execution** (On a host without an Nvidia GPU or with disabled drivers):
   ```bash
   # Temporarily hide CUDA runtime
   LD_LIBRARY_PATH=/nonexistent cargo run --release --bin stl23mf -- --gpu input.stl output.3mf
   ```
2. **Expected Outcome**:
   * The console displays a warning message on `stderr`:
     ```text
     Warning: GPU acceleration not available (CUDA initialization failed); falling back to CPU voxel repair.
     ```
   * The remeshing phase completes using the standard CPU-based fallback.
   * The output mesh is successfully generated at `output.3mf`.
