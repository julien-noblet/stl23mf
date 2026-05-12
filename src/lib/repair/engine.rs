use crate::error::Result;
use crate::models::mesh::Mesh;
use crate::repair::topological::{count_open_edges, repair_holes, repair_holes_with_profile};
use crate::repair::voxel::repair_voxel_with_mode;

const VOXEL_MIN_OPEN_EDGES: usize = 10_000;
const POST_VOXEL_WELD_EPSILON: f32 = 5e-4;
const POST_VOXEL_MAX_REPAIR_PASSES: usize = 8;

pub struct RepairEngine {
    pub paranoid: bool,
    pub voxel_resolution: Option<f32>,
    pub low_memory: bool,
    pub max_ram_bytes: Option<u64>,
}

impl RepairEngine {
    pub fn new(
        paranoid: bool,
        voxel_resolution: Option<f32>,
        low_memory: bool,
        max_ram_bytes: Option<u64>,
    ) -> Self {
        Self {
            paranoid,
            voxel_resolution,
            low_memory,
            max_ram_bytes,
        }
    }

    pub fn repair(&self, mesh: Mesh) -> Result<Mesh> {
        let mut mesh = mesh;
        
        // 1. Always attempt topological repair first
        mesh = repair_holes(mesh)?;
        let remaining_open_edges = count_open_edges(&mesh);
        log::info!("Topological repair left {} open edges", remaining_open_edges);
        
        // 2. Run voxel repair only when explicitly requested or truly necessary.
        // This avoids OOM on very large meshes.
        let should_try_voxel = if self.paranoid {
            true
        } else {
            remaining_open_edges >= VOXEL_MIN_OPEN_EDGES
        };

        if should_try_voxel {
            let adaptive_resolution = if self.low_memory && self.voxel_resolution.is_none() {
                Some(1.0)
            } else {
                self.voxel_resolution
            };

            let input_mesh = mesh;
            match repair_voxel_with_mode(
                input_mesh,
                adaptive_resolution,
                self.low_memory,
                self.max_ram_bytes,
            ) {
                Ok(repaired) => {
                    mesh = repaired;
                }
                Err(error) => {
                    return Err(error.into());
                }
            }

            let open_after_voxel = count_open_edges(&mesh);
            if open_after_voxel > 0 {
                log::info!(
                    "Running aggressive final topological pass after voxel ({} open edges remaining)",
                    open_after_voxel
                );
                mesh = repair_holes_with_profile(
                    mesh,
                    POST_VOXEL_WELD_EPSILON,
                    POST_VOXEL_MAX_REPAIR_PASSES,
                )?;
                let open_after_final_topo = count_open_edges(&mesh);
                log::info!(
                    "Post-voxel topological pass left {} open edges",
                    open_after_final_topo
                );
            }
        }
        
        Ok(mesh)
    }
}
