use crate::error::{Result, Stl23mfError};
use crate::models::mesh::{Mesh, Triangle, Vertex};
use crate::repair::topological::{count_open_edges, repair_holes};
use crate::repair::progress::{ProgressCallback, VoxelProgress};
use baby_shark::mesh::polygon_soup::data_structure::PolygonSoup;
use baby_shark::mesh::traits::TriangleMesh;
use baby_shark::remeshing::voxel::{MeshingMethod, VoxelRemesher};
use nalgebra::Vector3;
use std::collections::HashMap;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const FALLBACK_CHUNK_TRIANGLE_TARGET: usize = 900_000;
const MIN_BUDGET_BYTES: u64 = 512 * 1024 * 1024;

#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct MemoryProfile {
    pub budget_bytes: u64,
    pub chunk_triangle_target: usize,
    pub target_cells_per_axis: f32,
    pub work_file_path: PathBuf,
}

pub fn repair_voxel(mesh: Mesh, resolution: Option<f32>) -> Result<Mesh> {
    repair_voxel_with_mode(mesh, resolution, false, None, false, &crate::repair::GpuBackend::Auto, None)
}

pub fn repair_voxel_with_mode(
    mesh: Mesh,
    resolution: Option<f32>,
    low_memory: bool,
    max_ram_bytes: Option<u64>,
    use_gpu: bool,
    backend: &crate::repair::GpuBackend,
    progress_callback: Option<ProgressCallback>,
) -> Result<Mesh> {
    if mesh.vertices.is_empty() || mesh.triangles.is_empty() {
        return Ok(mesh);
    }

    let profile = compute_memory_profile(max_ram_bytes);
    log::info!(
        "Voxel memory profile: budget={} MiB, chunk_target={}, target_cells_axis={:.0}, work_file={}",
        profile.budget_bytes / (1024 * 1024),
        profile.chunk_triangle_target,
        profile.target_cells_per_axis,
        profile.work_file_path.display()
    );

    let requested_voxel_size =
        resolution.unwrap_or_else(|| estimate_voxel_size(&mesh, profile.target_cells_per_axis));
    let voxel_size = fit_voxel_size_to_budget(&mesh, requested_voxel_size, profile.budget_bytes);
    let estimated_grid = estimate_grid_bytes(&mesh, voxel_size);
    log::info!(
        "Voxel repair: global remesh voxel={:.4} (est_grid={} MiB)",
        voxel_size,
        estimated_grid / (1024 * 1024)
    );

    if use_gpu {
        match crate::repair::gpu::repair_voxel_gpu(mesh.clone(), voxel_size, backend, progress_callback.as_ref()) {
            Ok(Some(gpu_mesh)) => {
                let open_edges = count_open_edges(&gpu_mesh);
                if open_edges > 0 {
                    if let Some(ref cb) = progress_callback {
                        cb(VoxelProgress {
                            stage: "Boundary Hole Filling".to_string(),
                            current_chunk: None,
                            total_chunks: None,
                            progress: 0.9,
                        });
                    }
                    return repair_holes(gpu_mesh);
                }
                return Ok(gpu_mesh);
            }
            Ok(None) => {
                eprintln!(
                    "Warning: GPU acceleration not available (CUDA/GPU initialization failed); falling back to CPU voxel repair."
                );
                log::warn!("GPU acceleration not available; falling back to CPU voxel repair.");
            }
            Err(e) => {
                return Err(e);
            }
        }
    }

    if let Some(ref cb) = progress_callback {
        cb(VoxelProgress {
            stage: "Voxel Remeshing".to_string(),
            current_chunk: None,
            total_chunks: None,
            progress: 0.1,
        });
    }

    let remeshed = remesh_single_mesh(&mesh, voxel_size);
    if let Ok(remeshed) = remeshed {
        if let Some(ref cb) = progress_callback {
            cb(VoxelProgress {
                stage: "Boundary Hole Filling".to_string(),
                current_chunk: None,
                total_chunks: None,
                progress: 0.8,
            });
        }
        let repaired = repair_holes(remeshed)?;
        let remaining_open_edges = count_open_edges(&repaired);
        log::info!(
            "Voxel repair complete: {} vertices, {} triangles, {} open edges",
            repaired.vertices.len(),
            repaired.triangles.len(),
            remaining_open_edges
        );
        if let Some(ref cb) = progress_callback {
            cb(VoxelProgress {
                stage: "Repair Complete".to_string(),
                current_chunk: None,
                total_chunks: None,
                progress: 1.0,
            });
        }
        return Ok(repaired);
    }

    // Chunk fallback only when explicitly in low-memory mode.
    if !low_memory {
        return Err(Stl23mfError::RepairFailed(
            "global voxel remesh failed and chunk fallback disabled (use --low-memory to enable chunk fallback)".to_string(),
        ));
    }

    if mesh.triangles.len() > profile.chunk_triangle_target {
        log::warn!(
            "Global voxel remesh failed; switching to low-memory chunked fallback (quality may degrade near chunk boundaries)."
        );
        return repair_voxel_chunked(mesh, resolution, &profile, progress_callback);
    }

    return Err(Stl23mfError::RepairFailed(
        "global voxel remesh failed in low-memory mode without chunking opportunity".to_string(),
    ));
}

fn fit_voxel_size_to_budget(mesh: &Mesh, requested_voxel_size: f32, budget_bytes: u64) -> f32 {
    let (min, max) = compute_bounds(mesh);
    let extent = max - min;
    let volume = (extent.x.max(1e-6) * extent.y.max(1e-6) * extent.z.max(1e-6)).max(1e-6);
    // Conservative, but not overly pessimistic: keeps quality up while still capping RAM.
    let bytes_per_cell = 12.0f32;
    let budget = budget_bytes as f32;
    let budget_limited_voxel = (volume * bytes_per_cell / budget).cbrt();
    budget_limited_voxel
        .min(requested_voxel_size)
        .clamp(0.05, 2.5)
}

fn estimate_grid_bytes(mesh: &Mesh, voxel_size: f32) -> u64 {
    let (min, max) = compute_bounds(mesh);
    let extent = max - min;
    let nx = (extent.x.max(1e-6) / voxel_size).ceil() as u64;
    let ny = (extent.y.max(1e-6) / voxel_size).ceil() as u64;
    let nz = (extent.z.max(1e-6) / voxel_size).ceil() as u64;
    let cells = nx.saturating_mul(ny).saturating_mul(nz);
    cells.saturating_mul(40)
}

#[doc(hidden)]
pub fn repair_voxel_chunked(
    mesh: Mesh,
    resolution: Option<f32>,
    profile: &MemoryProfile,
    progress_callback: Option<ProgressCallback>,
) -> Result<Mesh> {
    let chunks = split_triangles_into_spatial_chunks(&mesh, profile.chunk_triangle_target);
    log::info!(
        "Voxel chunked repair: {} triangles split into {} chunks",
        mesh.triangles.len(),
        chunks.len()
    );

    if let Some(ref cb) = progress_callback {
        cb(VoxelProgress {
            stage: "Starting chunked repair".to_string(),
            current_chunk: Some(0),
            total_chunks: Some(chunks.len()),
            progress: 0.0,
        });
    }

    let mut work_file = File::create(&profile.work_file_path).ok();
    if let Some(file) = work_file.as_mut() {
        let _ = writeln!(
            file,
            "triangles={} chunks={} budget_mib={} chunk_target={} target_cells_axis={:.0}",
            mesh.triangles.len(),
            chunks.len(),
            profile.budget_bytes / (1024 * 1024),
            profile.chunk_triangle_target,
            profile.target_cells_per_axis
        );
    }

    let mut merged = Mesh::new();

    for (chunk_index, triangle_indices) in chunks.iter().enumerate() {
        if let Some(ref cb) = progress_callback {
            cb(VoxelProgress {
                stage: format!("Remeshing chunk {}/{}", chunk_index + 1, chunks.len()),
                current_chunk: Some(chunk_index + 1),
                total_chunks: Some(chunks.len()),
                progress: (chunk_index as f32) / (chunks.len() as f32),
            });
        }

        let chunk_mesh = build_submesh(&mesh, triangle_indices);
        let voxel_size = resolution
            .unwrap_or_else(|| estimate_voxel_size(&chunk_mesh, profile.target_cells_per_axis));
        log::info!(
            "Chunk {}/{}: {} triangles, voxel {:.4}",
            chunk_index + 1,
            chunks.len(),
            chunk_mesh.triangles.len(),
            voxel_size
        );
        if let Some(file) = work_file.as_mut() {
            let _ = writeln!(
                file,
                "chunk={} triangles={} vertices={} voxel_size={:.5}",
                chunk_index + 1,
                chunk_mesh.triangles.len(),
                chunk_mesh.vertices.len(),
                voxel_size
            );
        }

        let repaired_chunk = match remesh_single_mesh(&chunk_mesh, voxel_size) {
            Ok(remeshed) => remeshed,
            Err(error) => {
                log::warn!(
                    "Chunk {} remesh failed: {}. Keeping original chunk geometry.",
                    chunk_index + 1,
                    error
                );
                chunk_mesh
            }
        };

        append_mesh(&mut merged, &repaired_chunk);
    }

    if let Some(ref cb) = progress_callback {
        cb(VoxelProgress {
            stage: "Boundary Hole Filling".to_string(),
            current_chunk: None,
            total_chunks: None,
            progress: 0.95,
        });
    }

    let repaired = repair_holes(merged)?;
    let remaining_open_edges = count_open_edges(&repaired);
    log::info!(
        "Voxel chunked repair complete: {} vertices, {} triangles, {} open edges",
        repaired.vertices.len(),
        repaired.triangles.len(),
        remaining_open_edges
    );

    if let Some(ref cb) = progress_callback {
        cb(VoxelProgress {
            stage: "Repair Complete".to_string(),
            current_chunk: None,
            total_chunks: None,
            progress: 1.0,
        });
    }

    Ok(repaired)
}

fn compute_memory_profile(max_ram_bytes: Option<u64>) -> MemoryProfile {
    let total_bytes = detect_total_memory_bytes().unwrap_or(2 * 1024 * 1024 * 1024);
    let safe_cap_bytes = detect_runtime_safe_cap_bytes().unwrap_or(total_bytes / 2);
    let min_budget = MIN_BUDGET_BYTES.min(safe_cap_bytes);
    let requested_budget = max_ram_bytes.unwrap_or(total_bytes / 2);
    let budget_bytes = requested_budget.clamp(min_budget, safe_cap_bytes);
    let budget_mib = budget_bytes / (1024 * 1024);

    let chunk_triangle_target = ((budget_mib as usize) * 1200)
        .clamp(250_000, 1_800_000)
        .max(FALLBACK_CHUNK_TRIANGLE_TARGET / 2);

    let target_cells_per_axis = ((budget_bytes as f64 / 8.0).cbrt() as f32).clamp(224.0, 1024.0);

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let work_file_path = std::env::temp_dir().join(format!(
        "stl23mf-voxel-{}-{}.work",
        std::process::id(),
        timestamp
    ));

    MemoryProfile {
        budget_bytes,
        chunk_triangle_target,
        target_cells_per_axis,
        work_file_path,
    }
}

fn detect_total_memory_bytes() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = meminfo.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kb = line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u64>().ok())?;
    Some(kb * 1024)
}

pub fn detect_available_memory_bytes() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = meminfo
        .lines()
        .find(|line| line.starts_with("MemAvailable:"))?;
    let kb = line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse::<u64>().ok())?;
    Some(kb * 1024)
}

pub fn detect_runtime_safe_cap_bytes() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;

    let parse_kib = |key: &str| -> Option<u64> {
        let line = meminfo.lines().find(|line| line.starts_with(key))?;
        line.split_whitespace().nth(1)?.parse::<u64>().ok()
    };

    let total = parse_kib("MemTotal:")?.saturating_mul(1024);
    let available = parse_kib("MemAvailable:")?.saturating_mul(1024);

    let buffers = parse_kib("Buffers:").unwrap_or(0).saturating_mul(1024);
    let cached = parse_kib("Cached:").unwrap_or(0).saturating_mul(1024);
    let sreclaimable = parse_kib("SReclaimable:").unwrap_or(0).saturating_mul(1024);
    let buff_cache = buffers.saturating_add(cached).saturating_add(sreclaimable);

    let safe_cap = available.saturating_add(buff_cache / 2);
    Some(safe_cap.min(total))
}

pub fn parse_ram_limit(value: &str) -> Result<u64> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(Stl23mfError::ValidationFailed(
            "--max-ram cannot be empty".to_string(),
        ));
    }

    let split_at = trimmed
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(trimmed.len());
    let (number_part, unit_part) = trimmed.split_at(split_at);

    let number: f64 = number_part.parse().map_err(|_| {
        Stl23mfError::ValidationFailed(format!("Invalid --max-ram value: {}", value))
    })?;

    let unit = unit_part.trim().to_ascii_lowercase();
    let multiplier = match unit.as_str() {
        "" | "b" => 1.0,
        "k" | "kb" | "kib" => 1024.0,
        "m" | "mb" | "mib" => 1024.0 * 1024.0,
        "g" | "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        "t" | "tb" | "tib" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        other => {
            return Err(Stl23mfError::ValidationFailed(format!(
                "Unsupported --max-ram unit '{}'. Use B, M, G, MiB, GiB, etc.",
                other
            )));
        }
    };

    Ok((number * multiplier) as u64)
}

fn remesh_single_mesh(mesh: &Mesh, voxel_size: f32) -> Result<Mesh> {
    let soup = mesh_to_polygon_soup(mesh);
    let mut remesher = VoxelRemesher::default()
        .with_voxel_size(voxel_size)
        .with_meshing_method(MeshingMethod::Manifold);

    let remeshed = remesher.remesh(&soup).ok_or_else(|| {
        Stl23mfError::RepairFailed("voxel remeshing failed to produce a mesh".to_string())
    })?;

    Ok(polygon_soup_to_mesh(&remeshed))
}

fn split_triangles_into_spatial_chunks(mesh: &Mesh, target: usize) -> Vec<Vec<usize>> {
    if mesh.triangles.len() <= target {
        return vec![(0..mesh.triangles.len()).collect()];
    }

    let (min, max) = compute_bounds(mesh);
    let extent = max - min;
    let (axis, min_axis, axis_len) = if extent.x >= extent.y && extent.x >= extent.z {
        (0usize, min.x, extent.x.max(1e-6))
    } else if extent.y >= extent.x && extent.y >= extent.z {
        (1usize, min.y, extent.y.max(1e-6))
    } else {
        (2usize, min.z, extent.z.max(1e-6))
    };

    let chunk_count = ((mesh.triangles.len() + target - 1) / target).max(1);
    let mut coarse_buckets: Vec<Vec<usize>> = (0..chunk_count).map(|_| Vec::new()).collect();

    for (triangle_index, triangle) in mesh.triangles.iter().enumerate() {
        let centroid = triangle_centroid_axis(mesh, triangle, axis);
        let normalized = ((centroid - min_axis) / axis_len).clamp(0.0, 0.999_999);
        let bucket = (normalized * chunk_count as f32) as usize;
        coarse_buckets[bucket].push(triangle_index);
    }

    let mut chunks = Vec::new();
    for bucket in coarse_buckets {
        if bucket.is_empty() {
            continue;
        }
        if bucket.len() <= target {
            chunks.push(bucket);
            continue;
        }
        for part in bucket.chunks(target) {
            chunks.push(part.to_vec());
        }
    }

    if chunks.is_empty() {
        vec![(0..mesh.triangles.len()).collect()]
    } else {
        chunks
    }
}

fn triangle_centroid_axis(mesh: &Mesh, triangle: &Triangle, axis: usize) -> f32 {
    let va = &mesh.vertices[triangle.vertices[0]];
    let vb = &mesh.vertices[triangle.vertices[1]];
    let vc = &mesh.vertices[triangle.vertices[2]];
    match axis {
        0 => (va.x + vb.x + vc.x) / 3.0,
        1 => (va.y + vb.y + vc.y) / 3.0,
        _ => (va.z + vb.z + vc.z) / 3.0,
    }
}

fn build_submesh(source: &Mesh, triangle_indices: &[usize]) -> Mesh {
    let mut vertex_map: HashMap<usize, usize> = HashMap::new();
    let mut vertices = Vec::new();
    let mut triangles = Vec::with_capacity(triangle_indices.len());

    for &triangle_index in triangle_indices {
        let triangle = &source.triangles[triangle_index];
        let mut new_indices = [0usize; 3];

        for (i, source_vertex_index) in triangle.vertices.iter().enumerate() {
            let mapped_index = if let Some(index) = vertex_map.get(source_vertex_index) {
                *index
            } else {
                let new_index = vertices.len();
                vertex_map.insert(*source_vertex_index, new_index);
                vertices.push(source.vertices[*source_vertex_index].clone());
                new_index
            };
            new_indices[i] = mapped_index;
        }

        triangles.push(Triangle {
            vertices: new_indices,
            normal: triangle.normal,
        });
    }

    Mesh {
        vertices,
        triangles,
    }
}

fn append_mesh(destination: &mut Mesh, source: &Mesh) {
    let offset = destination.vertices.len();
    destination.vertices.extend(source.vertices.iter().cloned());
    destination
        .triangles
        .extend(source.triangles.iter().map(|triangle| Triangle {
            vertices: [
                triangle.vertices[0] + offset,
                triangle.vertices[1] + offset,
                triangle.vertices[2] + offset,
            ],
            normal: triangle.normal,
        }));
}

fn compute_bounds(mesh: &Mesh) -> (Vector3<f32>, Vector3<f32>) {
    let mut min = Vector3::new(f32::MAX, f32::MAX, f32::MAX);
    let mut max = Vector3::new(f32::MIN, f32::MIN, f32::MIN);

    for vertex in &mesh.vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
        max.x = max.x.max(vertex.x);
        max.y = max.y.max(vertex.y);
        max.z = max.z.max(vertex.z);
    }

    (min, max)
}

fn estimate_voxel_size(mesh: &Mesh, target_cells_per_axis: f32) -> f32 {
    let mut min = Vector3::new(f32::MAX, f32::MAX, f32::MAX);
    let mut max = Vector3::new(f32::MIN, f32::MIN, f32::MIN);

    for vertex in &mesh.vertices {
        min.x = min.x.min(vertex.x);
        min.y = min.y.min(vertex.y);
        min.z = min.z.min(vertex.z);
        max.x = max.x.max(vertex.x);
        max.y = max.y.max(vertex.y);
        max.z = max.z.max(vertex.z);
    }

    let extent = max - min;
    let longest_axis = extent.x.max(extent.y).max(extent.z);

    (longest_axis / target_cells_per_axis).clamp(0.1, 2.5)
}

fn mesh_to_polygon_soup(mesh: &Mesh) -> PolygonSoup<f32> {
    let vertices = mesh
        .vertices
        .iter()
        .map(|vertex| Vector3::new(vertex.x, vertex.y, vertex.z));
    let faces = mesh.triangles.iter().flat_map(|triangle| triangle.vertices);
    PolygonSoup::from_vertex_and_face_iters(vertices, faces)
}

fn polygon_soup_to_mesh(mesh: &PolygonSoup<f32>) -> Mesh {
    let vertices = <PolygonSoup<f32> as TriangleMesh>::vertices(mesh)
        .map(|vertex_id| {
            let [x, y, z] = <PolygonSoup<f32> as TriangleMesh>::position(mesh, vertex_id);
            Vertex { x, y, z }
        })
        .collect();

    let triangles = <PolygonSoup<f32> as TriangleMesh>::faces(mesh)
        .map(|face| Triangle {
            vertices: face,
            normal: None,
        })
        .collect();

    Mesh {
        vertices,
        triangles,
    }
}
