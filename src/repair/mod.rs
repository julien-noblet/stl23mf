pub mod cleanup;
pub mod normals;
pub mod welding;

pub use cleanup::{
    cap_boundary_holes, remove_degenerate_faces, remove_duplicate_faces,
    remove_non_manifold_sheets,
};
pub use normals::unify_normals;
pub use welding::{compact_vertices, weld_vertices};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RepairReport {
    pub initial_vertices: usize,
    pub final_vertices: usize,
    pub vertices_welded: usize,
    pub initial_triangles: usize,
    pub final_triangles: usize,
    pub degenerate_faces_removed: usize,
    pub duplicate_faces_removed: usize,
    pub internal_faces_removed: usize,
    pub holes_capped: usize,
    pub normals_flipped: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepairLevel {
    None,
    Light,
}

impl std::str::FromStr for RepairLevel {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "none" | "0" | "raw" => Ok(RepairLevel::None),
            "light" | "1" | "level-1" => Ok(RepairLevel::Light),
            other => Err(format!(
                "Unknown repair level '{}'. Valid levels: none, light",
                other
            )),
        }
    }
}

pub struct RepairPipeline {
    pub level: RepairLevel,
    pub weld_tolerance: f32,
}

impl Default for RepairPipeline {
    fn default() -> Self {
        Self {
            level: RepairLevel::Light,
            weld_tolerance: 1e-4,
        }
    }
}

impl RepairPipeline {
    pub fn new(level: RepairLevel) -> Self {
        Self {
            level,
            ..Default::default()
        }
    }

    pub fn with_weld_tolerance(mut self, tol: f32) -> Self {
        self.weld_tolerance = tol;
        self
    }

    pub fn apply(&self, mesh: &mut crate::mesh::Mesh) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();

        if self.level == RepairLevel::None {
            return RepairReport {
                initial_vertices,
                final_vertices: initial_vertices,
                vertices_welded: 0,
                initial_triangles,
                final_triangles: initial_triangles,
                degenerate_faces_removed: 0,
                duplicate_faces_removed: 0,
                internal_faces_removed: 0,
                holes_capped: 0,
                normals_flipped: 0,
            };
        }

        // 1. Weld coincident vertices
        let vertices_welded = weld_vertices(mesh, self.weld_tolerance);

        // 2. Remove degenerate faces (collapsed / zero-area)
        let degenerate_faces_removed = remove_degenerate_faces(mesh);

        // 3. Remove duplicate and opposing face pairs
        let duplicate_faces_removed = remove_duplicate_faces(mesh);

        // 4. Remove non-manifold internal sheets/fins
        let internal_faces_removed = remove_non_manifold_sheets(mesh);

        // 5. Cap simple closed boundary loops (holes)
        let holes_capped = cap_boundary_holes(mesh, 64);

        // 6. Compact vertices to purge unreferenced ones
        compact_vertices(mesh);

        // 7. Unify normals across shared edges and enforce outward orientation
        let normals_flipped = unify_normals(mesh);

        RepairReport {
            initial_vertices,
            final_vertices: mesh.vertex_count(),
            vertices_welded,
            initial_triangles,
            final_triangles: mesh.triangle_count(),
            degenerate_faces_removed,
            duplicate_faces_removed,
            internal_faces_removed,
            holes_capped,
            normals_flipped,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    #[test]
    fn test_repair_pipeline_report() {
        let mut mesh = Mesh::new();
        // Quad with duplicate vertices and an inverted normal, plus one collapsed triangle
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
        let _t1 = mesh.add_triangle(v0, v1, v2);

        // Duplicate vertices for second triangle
        let v3 = mesh.add_vertex(10.0, 10.0, 0.0); // dup of v2
        let v4 = mesh.add_vertex(0.0, 0.0, 0.0);   // dup of v0
        let v5 = mesh.add_vertex(0.0, 10.0, 0.0);
        // Deliberately conflicting winding order: v3 -> v4 -> v5
        // Edge is (v0, v2). In T1, it's v2 -> v0.
        // In T2 (before welding, v3 -> v4), which corresponds to v2 -> v0. Same direction!
        let _t2 = mesh.add_triangle(v3, v4, v5);

        // Degenerate triangle (collapsed indices)
        mesh.add_triangle(v0, v0, v1);

        assert_eq!(mesh.vertex_count(), 6);
        assert_eq!(mesh.triangle_count(), 3);

        let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-3);
        let report = pipeline.apply(&mut mesh);

        assert_eq!(report.initial_vertices, 6);
        assert_eq!(report.vertices_welded, 2);
        assert_eq!(report.degenerate_faces_removed, 1);
        assert_eq!(report.duplicate_faces_removed, 0);
        assert_eq!(report.internal_faces_removed, 0);
        assert_eq!(report.holes_capped, 0);
        assert_eq!(report.final_triangles, 2);
        assert_eq!(report.normals_flipped, 1);
    }
}
