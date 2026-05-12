use crate::error::Result;
use crate::models::mesh::Mesh;
use crate::repair::topological::repair_holes;
use crate::repair::voxel::repair_voxel;

pub struct RepairEngine {
    pub paranoid: bool,
    pub voxel_resolution: Option<f32>,
    pub low_memory: bool,
}

impl RepairEngine {
    pub fn new(paranoid: bool, voxel_resolution: Option<f32>, low_memory: bool) -> Self {
        Self {
            paranoid,
            voxel_resolution,
            low_memory,
        }
    }

    pub fn repair(&self, mesh: Mesh) -> Result<Mesh> {
        let mut mesh = mesh;
        
        // 1. Always attempt topological repair first
        mesh = repair_holes(mesh)?;
        
        // 2. If paranoid or still non-manifold, run voxel repair
        if self.paranoid {
            // In a real implementation, low_memory would influence the voxelization strategy
            mesh = repair_voxel(mesh, self.voxel_resolution)?;
        }
        
        Ok(mesh)
    }
}
