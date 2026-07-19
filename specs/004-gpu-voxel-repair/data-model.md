# Data Model Design: GPU-Accelerated Voxel Repair

This document details the in-memory data structures, validation rules, and state transitions used to manage GPU-accelerated voxel repair.

---

## 1. Data Structures

### `GpuConfig` (API & CLI Configuration)
Represents the configuration options passed by the user or API client to configure GPU execution.
* **Fields**:
  * `use_gpu` (bool): If `true`, the system will attempt to utilize GPU acceleration.
  * `backend` (enum `GpuBackend`): The target GPU backend.
    * Values: `CUDA`, `Vulkan`, `Auto`. Defaults to `Auto`.
  * `vram_limit` (Option<u64>): Maximum VRAM in bytes that the application is allowed to allocate. If omitted, the driver's default limits apply.

### `GpuMesh` (GPU Resource Allocation)
Represents the mesh vertex and index buffers uploaded to GPU memory (VRAM).
* **Fields**:
  * `vertices_ptr`: Pointer or handle to the allocated GPU buffer containing vertex coordinates (`f32` triples).
  * `triangles_ptr`: Pointer or handle to the allocated GPU buffer containing face indices (`u32` triples).
  * `vertex_count` (`usize`): Total number of vertices uploaded.
  * `triangle_count` (`usize`): Total number of triangles uploaded.

### `GpuVoxelGrid` (GPU Simulation Grid)
Represents the metadata and memory layout of the 3D voxel grid stored in VRAM.
* **Fields**:
  * `voxel_size` (`f32`): Size of a single voxel cell.
  * `dimensions` (`Vector3<u32>`): Number of grid cells along the X, Y, and Z axes.
  * `origin` (`Vector3<f32>`): Spatial coordinate of the grid's minimum bounds corner.
  * `grid_buffer_ptr`: Handle to the GPU buffer representing cell states (e.g. signed distance field values or occupancy flags).

---

## 2. Validation Rules

1. **Voxel Size Boundary**:
   * `voxel_size` must be strictly positive and clamp within a safe range (`0.01` to `5.0` units) to avoid massive VRAM allocation overflow.
2. **VRAM Limit Alignment**:
   * `vram_limit` (if specified) must be at least `64 MiB` to allow context initialization.
3. **Empty Input Guard**:
   * If `vertex_count` or `triangle_count` is `0`, the GPU pipeline must not allocate memory or launch kernels. It must immediately return an empty mesh.

---

## 3. State Transitions

The GPU repair pipeline transitions through the following states:

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Initializing : use_gpu == true
    Initializing --> HostFallback : GPU Not Found / Init Fail (Warns user)
    Initializing --> AllocatingVram : GPU Init Success
    AllocatingVram --> ExecutingVoxelization : Upload mesh data
    ExecutingVoxelization --> ExecutingMarchingCubes : Compute voxel overlap grid
    ExecutingMarchingCubes --> DownloadingMesh : Extract surface triangles
    DownloadingMesh --> ReleasingVram : Transfer data to Host RAM
    ReleasingVram --> HostFallback : VRAM Allocation/Kernel Fail (Error: VRAM OOM)
    ReleasingVram --> Finished : Download complete & safe release
    HostFallback --> Finished : standard CPU repair workflow runs
    Finished --> [*]
```
