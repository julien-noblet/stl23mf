pub mod engine;
pub mod topological;
pub mod voxel;
pub mod progress;
pub mod gpu;

use crate::diagnostics::analyze_mesh;
use crate::error::{Result, Stl23mfError};
use crate::models::mesh::Mesh;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default, clap::ValueEnum)]
#[serde(rename_all = "PascalCase")]
pub enum GpuBackend {
    #[value(name = "cuda")]
    Cuda,
    #[value(name = "vulkan")]
    Vulkan,
    #[default]
    #[value(name = "auto")]
    Auto,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GpuConfig {
    pub use_gpu: bool,
    pub backend: GpuBackend,
    pub vram_limit: Option<u64>,
}

impl Default for GpuConfig {
    fn default() -> Self {
        Self {
            use_gpu: false,
            backend: GpuBackend::Auto,
            vram_limit: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RepairConfig {
    pub repair_naked_edges: bool,
    pub repair_planar_holes: bool,
    pub repair_non_planar_holes: bool,
    pub repair_non_manifold_edges: bool,
    pub repair_inverted_normals: bool,
    pub repair_duplicate_faces: bool,
    pub repair_degenerate_faces: bool,
    pub repair_disjoint_shells: bool,
    pub voxel_fallback_allowed: bool,
    pub low_memory: bool,
    pub max_ram_bytes: Option<u64>,
    pub voxel_resolution: Option<f32>,
    pub use_gpu: bool,
    pub gpu_backend: GpuBackend,
    pub gpu: Option<GpuConfig>,
}

impl Default for RepairConfig {
    fn default() -> Self {
        Self {
            repair_naked_edges: true,
            repair_planar_holes: true,
            repair_non_planar_holes: true,
            repair_non_manifold_edges: true,
            repair_inverted_normals: true,
            repair_duplicate_faces: true,
            repair_degenerate_faces: true,
            repair_disjoint_shells: true,
            voxel_fallback_allowed: true,
            low_memory: false,
            max_ram_bytes: None,
            voxel_resolution: None,
            use_gpu: false,
            gpu_backend: GpuBackend::Auto,
            gpu: Some(GpuConfig::default()),
        }
    }
}

use crate::repair::progress::ProgressCallback;

pub fn repair_selective(
    mesh: Mesh,
    config: &RepairConfig,
    progress_callback: Option<ProgressCallback>,
) -> Result<Mesh> {
    // 1. Pre-repair analysis pass
    let analysis = analyze_mesh(&mesh);
    if analysis.defects.is_defect_free() {
        // Skip repair pipeline completely (US1)
        return Ok(mesh);
    }

    // 2. Validate dependent defect blocks (FR-008 / Q3)
    let hole_repair_requested =
        config.repair_naked_edges || config.repair_planar_holes || config.repair_non_planar_holes;
    if hole_repair_requested {
        if analysis.defects.degenerate_faces > 0 && !config.repair_degenerate_faces {
            return Err(Stl23mfError::DependentDefectBlocked(
                "Hole filling is blocked by unselected degenerate faces.".into(),
            ));
        }
        if analysis.defects.duplicate_faces > 0 && !config.repair_duplicate_faces {
            return Err(Stl23mfError::DependentDefectBlocked(
                "Hole filling is blocked by unselected duplicate faces.".into(),
            ));
        }
        if analysis.defects.non_manifold_edges > 0 && !config.repair_non_manifold_edges {
            return Err(Stl23mfError::DependentDefectBlocked(
                "Hole filling is blocked by unselected non-manifold edges.".into(),
            ));
        }
    }

    let mut repaired = mesh;

    // 3. Degenerate faces removal (FR-004)
    if config.repair_degenerate_faces && analysis.defects.degenerate_faces > 0 {
        let vertices = &repaired.vertices;
        let triangles = repaired
            .triangles
            .into_iter()
            .filter(|t| {
                let [a, b, c] = t.vertices;
                if a == b || b == c || a == c {
                    return false;
                }
                if a >= vertices.len() || b >= vertices.len() || c >= vertices.len() {
                    return false;
                }
                let va = &vertices[a];
                let vb = &vertices[b];
                let vc = &vertices[c];
                let ab = [vb.x - va.x, vb.y - va.y, vb.z - va.z];
                let ac = [vc.x - va.x, vc.y - va.y, vc.z - va.z];
                let cross_len_sq = (ab[1] * ac[2] - ab[2] * ac[1]).powi(2)
                    + (ab[2] * ac[0] - ab[0] * ac[2]).powi(2)
                    + (ab[0] * ac[1] - ab[1] * ac[0]).powi(2);
                cross_len_sq > 1e-24 // matching 1e-12 cross area (square is 1e-24)
            })
            .collect();
        repaired = Mesh {
            vertices: repaired.vertices,
            triangles,
        };
    }

    // 4. Duplicate faces removal
    if config.repair_duplicate_faces && analysis.defects.duplicate_faces > 0 {
        let mut unique_triangles = Vec::new();
        let mut seen = HashSet::new();
        for tri in repaired.triangles {
            let mut v_indices = tri.vertices;
            v_indices.sort();
            if seen.insert(v_indices) {
                unique_triangles.push(tri);
            }
        }
        repaired = Mesh {
            vertices: repaired.vertices,
            triangles: unique_triangles,
        };
    }

    // 5. Inverted Normals (orient consistently if possible - placeholder logic)
    // For now we don't have to do advanced normal traversal, topological holes covers basic cases.

    // 6. Hole filling (Naked edges / Planar holes)
    let run_topo_repair = (config.repair_naked_edges && analysis.defects.naked_edges > 0)
        || (config.repair_planar_holes && analysis.defects.planar_holes > 0);

    if run_topo_repair {
        repaired = topological::repair_holes(repaired)?;
    }

    // 7. Post-repair validation pass (FR-007 / Q1)
    let post_analysis = analyze_mesh(&repaired);
    let mut unresolved_targeted_defects = false;

    if config.repair_naked_edges && post_analysis.defects.naked_edges > 0 {
        unresolved_targeted_defects = true;
    }
    if config.repair_planar_holes && post_analysis.defects.planar_holes > 0 {
        unresolved_targeted_defects = true;
    }
    if config.repair_non_planar_holes && post_analysis.defects.non_planar_holes > 0 {
        unresolved_targeted_defects = true;
    }
    if config.repair_non_manifold_edges && post_analysis.defects.non_manifold_edges > 0 {
        unresolved_targeted_defects = true;
    }
    if config.repair_inverted_normals && post_analysis.defects.inverted_normals > 0 {
        unresolved_targeted_defects = true;
    }
    if config.repair_duplicate_faces && post_analysis.defects.duplicate_faces > 0 {
        unresolved_targeted_defects = true;
    }
    if config.repair_degenerate_faces && post_analysis.defects.degenerate_faces > 0 {
        unresolved_targeted_defects = true;
    }
    if config.repair_disjoint_shells && post_analysis.defects.disjoint_shells > 0 {
        unresolved_targeted_defects = true;
    }

    if unresolved_targeted_defects {
        // Fall back to voxel remeshing if allowed (Q4)
        if config.voxel_fallback_allowed {
            log::warn!(target: "global_voxel_fallback", "Topological repair failed. Falling back to global voxel remeshing.");

            match voxel::repair_voxel_with_mode(
                repaired,
                config.voxel_resolution,
                config.low_memory,
                config.max_ram_bytes,
                config.use_gpu,
                &config.gpu_backend,
                progress_callback.clone(),
            ) {
                Ok(voxel_repaired) => {
                    repaired = voxel_repaired;
                    // Re-validate post-voxel
                    let post_voxel_analysis = analyze_mesh(&repaired);
                    let mut unresolved_after_voxel = false;
                    if config.repair_naked_edges && post_voxel_analysis.defects.naked_edges > 0 {
                        unresolved_after_voxel = true;
                    }
                    if config.repair_planar_holes && post_voxel_analysis.defects.planar_holes > 0 {
                        unresolved_after_voxel = true;
                    }
                    if config.repair_non_planar_holes
                        && post_voxel_analysis.defects.non_planar_holes > 0
                    {
                        unresolved_after_voxel = true;
                    }
                    if config.repair_non_manifold_edges
                        && post_voxel_analysis.defects.non_manifold_edges > 0
                    {
                        unresolved_after_voxel = true;
                    }
                    if config.repair_inverted_normals
                        && post_voxel_analysis.defects.inverted_normals > 0
                    {
                        unresolved_after_voxel = true;
                    }
                    if config.repair_duplicate_faces
                        && post_voxel_analysis.defects.duplicate_faces > 0
                    {
                        unresolved_after_voxel = true;
                    }
                    if config.repair_degenerate_faces
                        && post_voxel_analysis.defects.degenerate_faces > 0
                    {
                        unresolved_after_voxel = true;
                    }
                    if config.repair_disjoint_shells
                        && post_voxel_analysis.defects.disjoint_shells > 0
                    {
                        unresolved_after_voxel = true;
                    }

                    if unresolved_after_voxel {
                        return Err(Stl23mfError::RepairValidationFailed(format!(
                            "Unresolved defects remained after voxel fallback: {:?}",
                            post_voxel_analysis.defects
                        )));
                    }
                }
                Err(err) => {
                    return Err(Stl23mfError::RepairValidationFailed(format!(
                        "Topological repair failed, and voxel fallback failed with: {}",
                        err
                    )));
                }
            }
        } else {
            return Err(Stl23mfError::RepairValidationFailed(format!(
                "Topological repair failed, and voxel fallback is disabled. Unresolved defects: {:?}",
                post_analysis.defects
            )));
        }
    }

    Ok(repaired)
}
