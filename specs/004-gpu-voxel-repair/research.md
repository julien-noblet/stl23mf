# Technical Research: GPU-Accelerated Voxel Repair

This document details the design decisions, rationales, and alternatives considered for implementing GPU-accelerated voxel mesh remeshing in the `stl23mf` project.

---

## 1. Primary GPU Backend: CUDA Integration

* **Decision**: Use the `cudarc` crate to load and launch pre-compiled PTX CUDA kernels.
* **Rationale**:
  * Provides a safe, modern Rust interface to the CUDA Driver and Runtime APIs.
  * Supports dynamic loading of CUDA libraries, which is critical for compiling the binary without requiring CUDA to be present at build time on all developer environments.
  * Allows loading pre-compiled PTX files dynamically at runtime, making distribution simpler.
* **Alternatives Considered**:
  * `cust`: A popular CUDA wrapper crate. While feature-complete, it has seen less active maintenance recently compared to `cudarc`, which is backed by the huggingface/candle ecosystem.
  * `rust-cuda`: A project allowing GPU kernels to be written in Rust. Rejected due to requiring a highly specific nighty toolchain and complex build configurations that violate the "Absolute Simplicity" core principle.
  * Raw FFI bindings (`cuda-sys`): High complexity and prone to unsafety. Rejecting in favor of the safer wrapper `cudarc`.

---

## 2. Cross-Platform GPU Backend: Vulkan/WebGPU Integration

* **Decision**: Use the `wgpu` crate with WGSL compute shaders as the secondary/cross-platform backend.
* **Rationale**:
  * `wgpu` is the standard WebGPU implementation in Rust. It automatically translates to Vulkan on Linux, Metal on macOS, and DX12 on Windows.
  * Provides a portable, high-performance GPU computing framework without platform-specific locking.
  * Allows compiling WGSL compute shaders at runtime or bundling them inside the binary, matching the portability of PTX CUDA kernels.
* **Alternatives Considered**:
  * `vulkano`: A safe Vulkan wrapper for Rust. Rejected because it is overly verbose, Vulkan-specific, and has a steep learning curve compared to the simpler and more portable `wgpu`.
  * `ash`: Raw Vulkan bindings. Rejected due to extreme boilerplates and complexity (violates YAGNI).

---

## 3. VRAM Out-of-Memory Handling

* **Decision**: Intercept CUDA/Vulkan allocation/launch failures and terminate execution immediately with a clear error.
* **Rationale**:
  * Aligns with the user's explicit preference (Q1: Option B) to terminate rather than fallback to CPU when VRAM is exhausted.
  * Prevents unexpected performance degradation (where a user assumes they are using the GPU but it runs on the CPU slowly).
  * Simplifies state management and avoids partial GPU-CPU execution corruption.
* **Alternatives Considered**:
  * Silent CPU fallback: Masking VRAM issues (rejected).
  * Auto-chunking fallback: Automatically splitting the mesh into smaller spatial chunks when a GPU OOM is hit. Rejected due to extreme implementation complexity and boundary sewing issues on the GPU.

---

## 4. GPU Voxelization & Remeshing Algorithm

* **Decision**: Run a parallel triangle-voxel intersection pass in GPU compute units, followed by a GPU-based marching cubes or dual-contouring step to extract the manifold mesh.
* **Rationale**:
  * Simple grid representations map perfectly to GPU 3D textures or linear buffers.
  * Voxelization (determining if a voxel cell overlaps any triangle) can be performed concurrently for all cells.
  * Marching cubes is highly parallel, where each voxel cell evaluates its triangulation table independently.
* **Alternatives Considered**:
  * Sparse Voxel Octree (SVO): More memory efficient but extremely complex to traverse and build in parallel on the GPU. Violates YAGNI unless model scale exceeds standard desktop VRAM limits.
