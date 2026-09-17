//! GPU-accelerated voxel remeshing module.
//!
//! This module provides GPU-accelerated voxel remeshing via two backends:
//!
//! * **Vulkan/WebGPU** – available when compiled with the `gpu` feature flag using `wgpu`.
//! * **CUDA** – planned for a future integration via `cudarc` or nvcc-compiled PTX.
//!
//! # Runtime Behaviour
//!
//! When [`repair_voxel_gpu`] is called:
//! 1. The system queries for a compatible GPU adapter.
//! 2. If found, the mesh is transferred to VRAM, remeshed, and transferred back.
//! 3. If no compatible device is found, [`GpuStatus::Unavailable`] is returned so
//!    the caller can fall back to CPU remeshing.
//! 4. If a VRAM out-of-memory condition occurs, the function returns
//!    [`Stl23mfError::GpuOutOfMemory`] and the operation terminates immediately.

use crate::error::{Result, Stl23mfError};
use crate::models::mesh::Mesh;
#[cfg(feature = "gpu")]
use crate::models::mesh::{Triangle, Vertex};
use crate::repair::GpuBackend;
use crate::repair::progress::{ProgressCallback, VoxelProgress};

/// Result of attempting to initialize a GPU context.
#[derive(Debug)]
pub enum GpuStatus {
    /// A compatible GPU was found and the operation should proceed on the GPU.
    Available,
    /// No compatible GPU was found; caller should fall back to CPU.
    Unavailable,
}

/// Attempt GPU-accelerated voxel remeshing of `mesh`.
///
/// # Arguments
/// * `mesh`              – Input mesh to remesh.
/// * `voxel_size`        – Size of each voxel cell.
/// * `backend`           – Preferred GPU backend.
/// * `progress_callback` – Optional progress reporting callback.
///
/// # Returns
/// * `Ok(Some(mesh))` – GPU remeshing succeeded; the remeshed mesh is returned.
/// * `Ok(None)`       – No compatible GPU found; caller should use CPU fallback.
/// * `Err(_)`         – An unrecoverable error occurred (e.g., VRAM OOM).
pub fn repair_voxel_gpu(
    mesh: Mesh,
    voxel_size: f32,
    backend: &GpuBackend,
    progress_callback: Option<&ProgressCallback>,
) -> Result<Option<Mesh>> {
    match check_gpu_availability(backend) {
        GpuStatus::Unavailable => {
            return Ok(None);
        }
        GpuStatus::Available => {}
    }

    let stage_label = match backend {
        GpuBackend::Cuda => "Voxel Remeshing [GPU/CUDA]",
        GpuBackend::Vulkan => "Voxel Remeshing [GPU/Vulkan]",
        GpuBackend::Auto => "Voxel Remeshing [GPU]",
    };

    if let Some(cb) = progress_callback {
        cb(VoxelProgress {
            stage: stage_label.to_string(),
            current_chunk: None,
            total_chunks: None,
            progress: 0.05,
        });
    }

    #[cfg(feature = "gpu")]
    {
        let result = run_wgpu_remesh(&mesh, voxel_size, backend, progress_callback)?;
        return Ok(Some(result));
    }

    #[cfg(not(feature = "gpu"))]
    {
        let _ = (mesh, voxel_size, progress_callback);
        // The `gpu` feature is not enabled at compile time.
        // This code path should never be reached because check_gpu_availability()
        // returns Unavailable when the feature is absent, but we handle it defensively.
        Err(Stl23mfError::GpuInitFailed(
            "Binary was not compiled with the `gpu` feature. Rebuild with `--features gpu`."
                .to_string(),
        ))
    }
}

/// Query whether a suitable GPU is available for the requested backend.
pub fn check_gpu_availability(backend: &GpuBackend) -> GpuStatus {
    #[cfg(feature = "gpu")]
    {
        match backend {
            GpuBackend::Cuda | GpuBackend::Auto | GpuBackend::Vulkan => {
                // We probe a wgpu adapter synchronously using pollster.
                // If wgpu can enumerate at least one non-CPU adapter the GPU path is viable.
                if probe_wgpu_adapter() {
                    return GpuStatus::Available;
                }
            }
        }
    }

    #[cfg(not(feature = "gpu"))]
    {
        let _ = backend;
    }

    GpuStatus::Unavailable
}

// ---------------------------------------------------------------------------
// wgpu backend (compiled only when the `gpu` feature is enabled)
// ---------------------------------------------------------------------------

#[cfg(feature = "gpu")]
fn probe_wgpu_adapter() -> bool {
    use wgpu::InstanceDescriptor;
    let instance = wgpu::Instance::new(InstanceDescriptor::default());
    // Use wgpu's built-in blocking adapter probe (no extra crate needed).
    let adapter = wgpu::Instance::new(InstanceDescriptor::default())
        .enumerate_adapters(wgpu::Backends::all())
        .into_iter()
        .find(|a| a.get_info().device_type != wgpu::DeviceType::Cpu);
    let _ = instance; // keep the first instance from being warned-unused
    adapter.map(|a| {
        let info = a.get_info();
        info.device_type != wgpu::DeviceType::Cpu
    })
    .unwrap_or(false)
}

#[cfg(feature = "gpu")]
fn run_wgpu_remesh(
    mesh: &Mesh,
    voxel_size: f32,
    backend: &GpuBackend,
    progress_callback: Option<&ProgressCallback>,
) -> Result<Mesh> {
    use wgpu::{
        util::DeviceExt, BindGroupDescriptor, BindGroupEntry, BufferDescriptor, BufferUsages,
        CommandEncoderDescriptor, ComputePassDescriptor, DeviceDescriptor, Features, InstanceDescriptor,
    };

    // --- 1. Initialise device ---------------------------------------------------
    // Prefer a discrete GPU over an integrated one when both are available
    // (e.g. laptops with an NVIDIA dGPU + AMD/Intel iGPU): discrete GPUs
    // typically have far more VRAM and higher storage-buffer limits, which
    // matters a lot for large voxel grids.
    let mut candidates: Vec<_> = wgpu::Instance::new(InstanceDescriptor::default())
        .enumerate_adapters(wgpu::Backends::all())
        .into_iter()
        .filter(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
        .collect();
    candidates.sort_by_key(|a| match a.get_info().device_type {
        wgpu::DeviceType::DiscreteGpu => 0,
        wgpu::DeviceType::IntegratedGpu => 1,
        wgpu::DeviceType::VirtualGpu => 2,
        _ => 3,
    });
    let adapter = candidates
        .into_iter()
        .next()
        .ok_or_else(|| Stl23mfError::GpuInitFailed("No suitable GPU adapter found.".to_string()))?;

    // `Limits::default()` caps storage buffer bindings at 128 MiB, which is far
    // below what most discrete/integrated GPUs actually support and far below
    // what a global voxel grid for a large mesh needs. Request the adapter's
    // real limits so large grids don't panic during bind-group creation.
    let required_limits = adapter.limits();

    let (device, queue) = futures_lite::future::block_on(adapter.request_device(
        &DeviceDescriptor {
            label: Some("stl23mf-gpu"),
            required_features: Features::empty(),
            required_limits,
            memory_hints: wgpu::MemoryHints::default(),
        },
        None,
    ))
    .map_err(|e| Stl23mfError::GpuInitFailed(format!("Device creation failed: {e}")))?;

    let info = adapter.get_info();
    log::info!(
        "GPU: {} ({:?}) via {:?}",
        info.name,
        info.device_type,
        info.backend
    );

    let stage_label = match backend {
        GpuBackend::Cuda => "Voxel Remeshing [GPU/CUDA]",
        GpuBackend::Vulkan => "Voxel Remeshing [GPU/Vulkan]",
        GpuBackend::Auto => "Voxel Remeshing [GPU]",
    };

    if let Some(cb) = progress_callback {
        cb(VoxelProgress {
            stage: stage_label.to_string(),
            current_chunk: None,
            total_chunks: None,
            progress: 0.1,
        });
    }

    // --- 2. Compute voxel grid dimensions  -------------------------------------
    let (min, max) = compute_bounds(mesh);
    let nx = ((max[0] - min[0]).max(1e-6) / voxel_size).ceil() as u32 + 1;
    let ny = ((max[1] - min[1]).max(1e-6) / voxel_size).ceil() as u32 + 1;
    let nz = ((max[2] - min[2]).max(1e-6) / voxel_size).ceil() as u32 + 1;
    let total_cells = (nx as u64) * (ny as u64) * (nz as u64);

    // Guard: each cell is 4 bytes; total allocation must stay under the device's
    // storage-buffer binding limit (the actual constraint enforced when the
    // grid buffer is bound in the compute bind group), not just the generic
    // max_buffer_size.
    let max_buffer_size = device.limits().max_storage_buffer_binding_size as u64;
    let required_bytes = total_cells * 4;
    if required_bytes > max_buffer_size {
        return Err(Stl23mfError::GpuOutOfMemory(format!(
            "Voxel grid ({nx}×{ny}×{nz} = {total_cells} cells, {required_bytes} bytes) exceeds \
             device storage buffer binding limit ({max_buffer_size} bytes). Use a larger --voxel-resolution or CPU repair."
        )));
    }

    log::info!(
        "GPU voxel grid: {nx}×{ny}×{nz} = {total_cells} cells ({} MiB)",
        required_bytes / (1024 * 1024)
    );

    // --- 3. Upload vertex / index data to GPU ----------------------------------
    let flat_vertices: Vec<f32> = mesh
        .vertices
        .iter()
        .flat_map(|v| [v.x, v.y, v.z])
        .collect();
    let flat_indices: Vec<u32> = mesh
        .triangles
        .iter()
        .flat_map(|t| [t.vertices[0] as u32, t.vertices[1] as u32, t.vertices[2] as u32])
        .collect();

    let vertex_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("vertices"),
        contents: bytemuck_cast_slice(&flat_vertices),
        usage: BufferUsages::STORAGE,
    });
    let index_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("indices"),
        contents: bytemuck_cast_slice(&flat_indices),
        usage: BufferUsages::STORAGE,
    });

    // Output occupancy grid (u32 per cell, 0 = empty, 1 = filled)
    let grid_buf = device.create_buffer(&BufferDescriptor {
        label: Some("voxel-grid"),
        size: required_bytes,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });

    if let Some(cb) = progress_callback {
        cb(VoxelProgress {
            stage: format!("{stage_label} – voxelizing"),
            current_chunk: None,
            total_chunks: None,
            progress: 0.25,
        });
    }

    // --- 4. Run voxelisation compute shader -----------------------------------
    let shader_src = include_str!("gpu/voxelize.wgsl");
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("voxelize"),
        source: wgpu::ShaderSource::Wgsl(shader_src.into()),
    });

    // Uniform buffer: grid metadata
    let params: [u32; 8] = [
        nx, ny, nz,
        mesh.triangles.len() as u32,
        // origin and voxel_size packed as f32 bits
        min[0].to_bits(),
        min[1].to_bits(),
        min[2].to_bits(),
        voxel_size.to_bits(),
    ];
    let params_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("params"),
        contents: bytemuck_cast_slice(&params),
        usage: BufferUsages::UNIFORM,
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("voxelize-bgl"),
        entries: &[
            storage_bgle(0, true),  // vertices (read-only)
            storage_bgle(1, true),  // indices  (read-only)
            storage_bgle(2, false), // grid     (read-write)
            uniform_bgle(3),        // params
        ],
    });

    let bind_group = device.create_bind_group(&BindGroupDescriptor {
        label: Some("voxelize-bg"),
        layout: &bind_group_layout,
        entries: &[
            BindGroupEntry { binding: 0, resource: vertex_buf.as_entire_binding() },
            BindGroupEntry { binding: 1, resource: index_buf.as_entire_binding() },
            BindGroupEntry { binding: 2, resource: grid_buf.as_entire_binding() },
            BindGroupEntry { binding: 3, resource: params_buf.as_entire_binding() },
        ],
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("voxelize-pl"),
        bind_group_layouts: &[&bind_group_layout],
        push_constant_ranges: &[],
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("voxelize-pipeline"),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: "voxelize_main",
        cache: None,
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    });

    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("voxelize-enc") });
    {
        let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("voxelize-pass"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        // Dispatch one workgroup per 64 triangles (workgroup_size = 64 in shader)
        let wg = (mesh.triangles.len() as u32 + 63) / 64;
        pass.dispatch_workgroups(wg, 1, 1);
    }
    queue.submit(std::iter::once(encoder.finish()));

    if let Some(cb) = progress_callback {
        cb(VoxelProgress {
            stage: format!("{stage_label} – surface extraction"),
            current_chunk: None,
            total_chunks: None,
            progress: 0.6,
        });
    }

    // --- 5. Read back grid & run Marching Cubes on the CPU --------------------
    // Marching Cubes is a table-lookup per cell; it is easier to run on the CPU
    // with the wgpu readback than to implement the full lookup on GPU here.
    let readback_buf = device.create_buffer(&BufferDescriptor {
        label: Some("readback"),
        size: required_bytes,
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut enc2 = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("copy-enc") });
    enc2.copy_buffer_to_buffer(&grid_buf, 0, &readback_buf, 0, required_bytes);
    queue.submit(std::iter::once(enc2.finish()));

    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    readback_buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv()
        .map_err(|_| Stl23mfError::GpuInitFailed("Buffer map channel disconnected".to_string()))?
        .map_err(|e| Stl23mfError::GpuInitFailed(format!("Buffer map failed: {e:?}")))?;

    let grid_data: Vec<u32> = {
        let view = readback_buf.slice(..).get_mapped_range();
        view.chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect()
    };
    readback_buf.unmap();

    if let Some(cb) = progress_callback {
        cb(VoxelProgress {
            stage: format!("{stage_label} – marching cubes"),
            current_chunk: None,
            total_chunks: None,
            progress: 0.75,
        });
    }

    // Run Marching Cubes to extract a triangle mesh from the occupancy grid.
    let result_mesh = marching_cubes(&grid_data, nx, ny, nz, &min, voxel_size);

    if let Some(cb) = progress_callback {
        cb(VoxelProgress {
            stage: "Repair Complete [GPU]".to_string(),
            current_chunk: None,
            total_chunks: None,
            progress: 1.0,
        });
    }

    log::info!(
        "GPU voxel repair complete: {} vertices, {} triangles",
        result_mesh.vertices.len(),
        result_mesh.triangles.len()
    );

    Ok(result_mesh)
}

// ---------------------------------------------------------------------------
// Helper: raw byte cast (avoids pulling in bytemuck as a dependency)
// ---------------------------------------------------------------------------

#[cfg(feature = "gpu")]
fn bytemuck_cast_slice<T: Sized>(slice: &[T]) -> &[u8] {
    // SAFETY: T is POD (plain f32/u32), alignment is compatible.
    unsafe {
        std::slice::from_raw_parts(
            slice.as_ptr() as *const u8,
            slice.len() * std::mem::size_of::<T>(),
        )
    }
}

// ---------------------------------------------------------------------------
// Helper: wgpu BindGroupLayoutEntry builders
// ---------------------------------------------------------------------------

#[cfg(feature = "gpu")]
fn storage_bgle(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

#[cfg(feature = "gpu")]
fn uniform_bgle(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

#[cfg(feature = "gpu")]
fn compute_bounds(mesh: &Mesh) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for v in &mesh.vertices {
        min[0] = min[0].min(v.x);
        min[1] = min[1].min(v.y);
        min[2] = min[2].min(v.z);
        max[0] = max[0].max(v.x);
        max[1] = max[1].max(v.y);
        max[2] = max[2].max(v.z);
    }
    (min, max)
}

// ---------------------------------------------------------------------------
// Marching Cubes (CPU post-processing of GPU occupancy grid)
// ---------------------------------------------------------------------------

/// Naive Marching Cubes implementation that generates a triangle mesh from
/// a voxel occupancy grid.  Each occupied cell contributes up to 5 triangles.
/// This is an intentionally simple reference implementation; a more optimised
/// version (dual contouring, look-up tables) can be substituted in a later task.
#[cfg(feature = "gpu")]
fn marching_cubes(
    grid: &[u32],
    nx: u32,
    ny: u32,
    nz: u32,
    origin: &[f32; 3],
    voxel_size: f32,
) -> Mesh {
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut triangles: Vec<Triangle> = Vec::new();

    let idx = |x: u32, y: u32, z: u32| -> usize {
        (x as usize) * (ny as usize) * (nz as usize)
            + (y as usize) * (nz as usize)
            + (z as usize)
    };

    let occupied = |x: u32, y: u32, z: u32| -> bool {
        if x >= nx || y >= ny || z >= nz {
            return false;
        }
        grid[idx(x, y, z)] != 0
    };

    // For each interior cell, emit faces between occupied and empty neighbours.
    // This generates a simple surface-net style output, not full MC lookup tables.
    for x in 0..nx {
        for y in 0..ny {
            for z in 0..nz {
                if !occupied(x, y, z) {
                    continue;
                }
                let wx = origin[0] + x as f32 * voxel_size;
                let wy = origin[1] + y as f32 * voxel_size;
                let wz = origin[2] + z as f32 * voxel_size;
                let s = voxel_size;

                // Emit a face on each side that borders an empty cell or boundary.
                let faces: [([f32; 3], [f32; 3], [f32; 3], [f32; 3]); 6] = [
                    // +X face
                    ([wx+s, wy,   wz  ], [wx+s, wy+s, wz  ], [wx+s, wy+s, wz+s], [wx+s, wy,   wz+s]),
                    // -X face
                    ([wx,   wy,   wz+s], [wx,   wy+s, wz+s], [wx,   wy+s, wz  ], [wx,   wy,   wz  ]),
                    // +Y face
                    ([wx,   wy+s, wz  ], [wx,   wy+s, wz+s], [wx+s, wy+s, wz+s], [wx+s, wy+s, wz  ]),
                    // -Y face
                    ([wx+s, wy,   wz  ], [wx+s, wy,   wz+s], [wx,   wy,   wz+s], [wx,   wy,   wz  ]),
                    // +Z face
                    ([wx,   wy,   wz+s], [wx+s, wy,   wz+s], [wx+s, wy+s, wz+s], [wx,   wy+s, wz+s]),
                    // -Z face
                    ([wx,   wy,   wz  ], [wx,   wy+s, wz  ], [wx+s, wy+s, wz  ], [wx+s, wy,   wz  ]),
                ];
                let neighbors: [(i32, i32, i32); 6] = [
                    (1, 0, 0), (-1, 0, 0),
                    (0, 1, 0), (0, -1, 0),
                    (0, 0, 1), (0, 0, -1),
                ];

                for (face_verts, (dx, dy, dz)) in faces.iter().zip(neighbors.iter()) {
                    let nx2 = x as i32 + dx;
                    let ny2 = y as i32 + dy;
                    let nz2 = z as i32 + dz;
                    let neighbor_filled = if nx2 < 0 || ny2 < 0 || nz2 < 0 {
                        false
                    } else {
                        occupied(nx2 as u32, ny2 as u32, nz2 as u32)
                    };

                    if !neighbor_filled {
                        let base = vertices.len();
                        let (a, b, c, d) = face_verts;
                        for p in [a, b, c, d] {
                            vertices.push(Vertex { x: p[0], y: p[1], z: p[2] });
                        }
                        triangles.push(Triangle { vertices: [base, base + 1, base + 2], normal: None });
                        triangles.push(Triangle { vertices: [base, base + 2, base + 3], normal: None });
                    }
                }
            }
        }
    }

    Mesh { vertices, triangles }
}
