use crate::diagnostics::analyze_mesh;
use crate::error::Result;
use crate::models::mesh::Mesh;
use crate::repair::topological::{count_open_edges, repair_holes, repair_holes_with_profile};
use crate::repair::voxel::repair_voxel_with_mode;
use crate::repair::progress::ProgressCallback;
use crate::repair::{repair_selective, RepairConfig};

const POST_VOXEL_WELD_EPSILON: f32 = 5e-4;
const POST_VOXEL_MAX_REPAIR_PASSES: usize = 8;

pub struct RepairEngine {
    pub paranoid: bool,
    pub voxel_resolution: Option<f32>,
    pub low_memory: bool,
    pub max_ram_bytes: Option<u64>,
    pub log_format: String,
    pub config: RepairConfig,
}

impl RepairEngine {
    pub fn new(
        paranoid: bool,
        voxel_resolution: Option<f32>,
        low_memory: bool,
        max_ram_bytes: Option<u64>,
        log_format: String,
        config: RepairConfig,
    ) -> Self {
        let mut config = config;
        config.low_memory = low_memory;
        config.max_ram_bytes = max_ram_bytes;
        config.voxel_resolution = voxel_resolution;
        Self {
            paranoid,
            voxel_resolution,
            low_memory,
            max_ram_bytes,
            log_format,
            config,
        }
    }

    pub fn repair(&self, mesh: Mesh, file_name: &str, progress_callback: Option<ProgressCallback>) -> Result<Mesh> {
        // 1. Perform pre-repair check (FR-001)
        let analysis = analyze_mesh(&mesh);

        // 2. Log pre-repair check event (FR-005 / US3)
        if self.log_format == "json" {
            crate::logging::json::log_json(
                "mesh_analysis",
                serde_json::json!({
                    "file": file_name,
                    "vertex_count": analysis.vertex_count,
                    "triangle_count": analysis.triangle_count,
                    "defects": {
                        "naked_edges": analysis.defects.naked_edges,
                        "planar_holes": analysis.defects.planar_holes,
                        "non_planar_holes": analysis.defects.non_planar_holes,
                        "non_manifold_edges": analysis.defects.non_manifold_edges,
                        "inverted_normals": analysis.defects.inverted_normals,
                        "duplicate_faces": analysis.defects.duplicate_faces,
                        "degenerate_faces": analysis.defects.degenerate_faces,
                        "disjoint_shells": analysis.defects.disjoint_shells,
                    }
                }),
            );
        } else {
            println!("Analysis results for {}:", file_name);
            println!("  --> {} Naked edges", analysis.defects.naked_edges);
            println!("  --> {} Planar holes", analysis.defects.planar_holes);
            println!(
                "  --> {} Non-Planar holes",
                analysis.defects.non_planar_holes
            );
            println!(
                "  --> {} Non-Manifold edges",
                analysis.defects.non_manifold_edges
            );
            println!(
                "  --> {} Inverted normals",
                analysis.defects.inverted_normals
            );
            println!("  --> {} Duplicate faces", analysis.defects.duplicate_faces);
            println!(
                "  --> {} Degenerate faces",
                analysis.defects.degenerate_faces
            );
            println!("  --> {} Disjoint shells", analysis.defects.disjoint_shells);
        }

        // 3. Conditional skip if mesh is defect-free (FR-003 / US1)
        if analysis.defects.is_defect_free() {
            if self.log_format == "json" {
                crate::logging::json::log_json(
                    "repair_skipped",
                    serde_json::json!({
                        "file": file_name,
                        "reason": "defect_free"
                    }),
                );
            } else {
                println!(
                    "No defects detected; skipping repair pipeline for {}.",
                    file_name
                );
            }
            return Ok(mesh);
        }

        // 4. Perform selective/paranoid repair
        if self.paranoid {
            // Paranoid mode: legacy behavior (force voxel remeshing directly)
            let mut mesh = repair_holes(mesh)?;
            let adaptive_resolution = if self.low_memory && self.voxel_resolution.is_none() {
                Some(1.0)
            } else {
                self.voxel_resolution
            };
            mesh = repair_voxel_with_mode(
                mesh,
                adaptive_resolution,
                self.low_memory,
                self.max_ram_bytes,
                self.config.use_gpu,
                &self.config.gpu_backend,
                progress_callback.clone(),
            )?;
            let open_after_voxel = count_open_edges(&mesh);
            if open_after_voxel > 0 {
                mesh = repair_holes_with_profile(
                    mesh,
                    POST_VOXEL_WELD_EPSILON,
                    POST_VOXEL_MAX_REPAIR_PASSES,
                )?;
            }
            Ok(mesh)
        } else {
            // New selective & conditional repair pipeline (US2)
            repair_selective(mesh, &self.config, progress_callback)
        }
    }
}
