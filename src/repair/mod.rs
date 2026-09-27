pub mod cleanup;
pub mod normals;
pub mod simplify;
pub mod welding;

pub use cleanup::{
    cap_boundary_holes, prune_orphan_islands, remove_degenerate_faces, remove_duplicate_faces,
    remove_non_manifold_sheets, split_tangent_seams,
};
pub use normals::unify_normals;
pub use simplify::{simplify_mesh, SimplifyOptions, SimplifyPreset, SymMat};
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
    pub islands_removed: usize,
    pub seams_split: usize,
    pub normals_flipped: usize,
    pub triangles_simplified: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepairLevel {
    None,
    Light,
    Medium,
    Max,
}

impl std::str::FromStr for RepairLevel {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "none" | "0" | "raw" => Ok(RepairLevel::None),
            "light" | "1" | "level-1" => Ok(RepairLevel::Light),
            "medium" | "med" => Ok(RepairLevel::Medium),
            "max" | "2" | "level-2" | "full" => Ok(RepairLevel::Max),
            other => Err(format!(
                "Unknown repair level '{}'. Valid levels: none, light, medium, max",
                other
            )),
        }
    }
}

pub struct RepairPipeline {
    pub level: RepairLevel,
    pub weld_tolerance: f32,
    pub min_island_faces: usize,
    pub simplify_options: Option<SimplifyOptions>,
}

impl Default for RepairPipeline {
    fn default() -> Self {
        Self {
            level: RepairLevel::Light,
            weld_tolerance: 1e-4,
            min_island_faces: 4,
            simplify_options: None,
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

    pub fn with_min_island_faces(mut self, min: usize) -> Self {
        self.min_island_faces = min;
        self
    }

    pub fn with_simplify_options(mut self, options: SimplifyOptions) -> Self {
        self.simplify_options = Some(options);
        self
    }

    pub fn apply(&self, mesh: &mut crate::mesh::Mesh) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();

        if self.level == RepairLevel::None && self.simplify_options.is_none() {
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
                islands_removed: 0,
                seams_split: 0,
                normals_flipped: 0,
                triangles_simplified: 0,
            };
        }

        let mut total_welded = 0;
        let mut total_degenerate = 0;
        let mut total_duplicate = 0;
        let mut total_internal = 0;
        let mut total_holes = 0;
        let mut total_islands = 0;
        let mut total_seams = 0;
        let mut total_normals_flipped = 0;
        let mut total_simplified = 0;

        let apply_light_pass = |m: &mut crate::mesh::Mesh,
                                weld_tol: f32|
         -> (usize, usize, usize, usize, usize, usize) {
            let w = weld_vertices(m, weld_tol);
            let deg = remove_degenerate_faces(m);
            let dup = remove_duplicate_faces(m);
            let int = remove_non_manifold_sheets(m);
            let h = cap_boundary_holes(m, 64);
            compact_vertices(m);
            let n = unify_normals(m);
            (w, deg, dup, int, h, n)
        };

        let apply_medium_pass = |m: &mut crate::mesh::Mesh,
                                 weld_tol: f32,
                                 min_island: usize|
         -> (usize, usize, usize, usize, usize, usize, usize, usize) {
            let (w, deg, dup, int, h, n) = apply_light_pass(m, weld_tol);
            let islands = prune_orphan_islands(m, min_island);
            if islands > 0 {
                compact_vertices(m);
            }
            let seams = split_tangent_seams(m);
            if seams > 0 {
                compact_vertices(m);
            }
            let n_extra = if islands > 0 || seams > 0 {
                unify_normals(m)
            } else {
                0
            };
            (w, deg, dup, int, h, islands, seams, n + n_extra)
        };

        match self.level {
            RepairLevel::None => {
                // If None was selected but simplify_options were explicitly set
                if let Some(ref opts) = self.simplify_options {
                    total_simplified += simplify_mesh(mesh, opts);
                }
            }
            RepairLevel::Light => {
                let (w, deg, dup, int, h, n) = apply_light_pass(mesh, self.weld_tolerance);
                total_welded += w;
                total_degenerate += deg;
                total_duplicate += dup;
                total_internal += int;
                total_holes += h;
                total_normals_flipped += n;

                // Explicit simplification if requested via options
                if let Some(ref opts) = self.simplify_options {
                    let simp = simplify_mesh(mesh, opts);
                    total_simplified += simp;
                    if simp > 0 {
                        let (w2, deg2, dup2, int2, h2, n2) =
                            apply_light_pass(mesh, self.weld_tolerance);
                        total_welded += w2;
                        total_degenerate += deg2;
                        total_duplicate += dup2;
                        total_internal += int2;
                        total_holes += h2;
                        total_normals_flipped += n2;
                    }
                }
            }
            RepairLevel::Medium | RepairLevel::Max => {
                let (w, deg, dup, int, h, isl, s, n) =
                    apply_medium_pass(mesh, self.weld_tolerance, self.min_island_faces);
                total_welded += w;
                total_degenerate += deg;
                total_duplicate += dup;
                total_internal += int;
                total_holes += h;
                total_islands += isl;
                total_seams += s;
                total_normals_flipped += n;

                // Simplification is strictly opt-in via simplify_options
                if let Some(ref opts) = self.simplify_options {
                    let simp = simplify_mesh(mesh, opts);
                    total_simplified += simp;
                    if simp > 0 {
                        let (w2, deg2, dup2, int2, h2, isl2, s2, n2) =
                            apply_medium_pass(mesh, self.weld_tolerance, self.min_island_faces);
                        total_welded += w2;
                        total_degenerate += deg2;
                        total_duplicate += dup2;
                        total_internal += int2;
                        total_holes += h2;
                        total_islands += isl2;
                        total_seams += s2;
                        total_normals_flipped += n2;
                    }
                }
            }
        }

        RepairReport {
            initial_vertices,
            final_vertices: mesh.vertex_count(),
            vertices_welded: total_welded,
            initial_triangles,
            final_triangles: mesh.triangle_count(),
            degenerate_faces_removed: total_degenerate,
            duplicate_faces_removed: total_duplicate,
            internal_faces_removed: total_internal,
            holes_capped: total_holes,
            islands_removed: total_islands,
            seams_split: total_seams,
            normals_flipped: total_normals_flipped,
            triangles_simplified: total_simplified,
        }
    }
}

/// Helper checking if mesh has open (degree 1) or non-manifold (degree >= 3) edges.
pub fn has_residual_defects(mesh: &crate::mesh::Mesh) -> bool {
    let mut edge_counts = std::collections::HashMap::new();
    for tri in &mesh.triangles {
        let (u, v, w) = (tri.v1, tri.v2, tri.v3);
        for &(a, b) in &[(u, v), (v, w), (w, u)] {
            let edge = if a < b { (a, b) } else { (b, a) };
            *edge_counts.entry(edge).or_insert(0usize) += 1;
        }
    }
    edge_counts.values().any(|&count| count != 2)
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
        let v4 = mesh.add_vertex(0.0, 0.0, 0.0); // dup of v0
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
        assert_eq!(report.triangles_simplified, 0);
    }

    #[test]
    fn test_repair_level_parsing() {
        assert_eq!("none".parse::<RepairLevel>().unwrap(), RepairLevel::None);
        assert_eq!("light".parse::<RepairLevel>().unwrap(), RepairLevel::Light);
        assert_eq!("medium".parse::<RepairLevel>().unwrap(), RepairLevel::Medium);
        assert_eq!("med".parse::<RepairLevel>().unwrap(), RepairLevel::Medium);
        assert_eq!("max".parse::<RepairLevel>().unwrap(), RepairLevel::Max);
        assert_eq!("full".parse::<RepairLevel>().unwrap(), RepairLevel::Max);
        assert!("invalid".parse::<RepairLevel>().is_err());
    }

    #[test]
    fn test_repair_pipeline_medium_prunes_islands_and_splits_seams() {
        let mut mesh = Mesh::new();
        let add_box = |m: &mut Mesh, ox: f32, oy: f32, oz: f32| {
            let v0 = m.add_vertex(ox, oy, oz);
            let v1 = m.add_vertex(ox + 10.0, oy, oz);
            let v2 = m.add_vertex(ox + 10.0, oy + 10.0, oz);
            let v3 = m.add_vertex(ox, oy + 10.0, oz);
            let v4 = m.add_vertex(ox, oy, oz + 10.0);
            let v5 = m.add_vertex(ox + 10.0, oy, oz + 10.0);
            let v6 = m.add_vertex(ox + 10.0, oy + 10.0, oz + 10.0);
            let v7 = m.add_vertex(ox, oy + 10.0, oz + 10.0);

            m.add_triangle(v0, v2, v1);
            m.add_triangle(v0, v3, v2);
            m.add_triangle(v4, v5, v6);
            m.add_triangle(v4, v6, v7);
            m.add_triangle(v0, v1, v5);
            m.add_triangle(v0, v5, v4);
            m.add_triangle(v3, v7, v6);
            m.add_triangle(v3, v6, v2);
            m.add_triangle(v0, v4, v7);
            m.add_triangle(v0, v7, v3);
            m.add_triangle(v1, v2, v6);
            m.add_triangle(v1, v6, v5);
        };

        add_box(&mut mesh, 0.0, 0.0, 0.0);
        add_box(&mut mesh, 10.0, 10.0, 0.0); // touching along edge
        // Stray floating triangle
        let s0 = mesh.add_vertex(50.0, 50.0, 50.0);
        let s1 = mesh.add_vertex(60.0, 50.0, 50.0);
        let s2 = mesh.add_vertex(50.0, 60.0, 50.0);
        mesh.add_triangle(s0, s1, s2);

        let pipeline = RepairPipeline::new(RepairLevel::Medium).with_weld_tolerance(1e-3);
        let report = pipeline.apply(&mut mesh);

        assert_eq!(report.islands_removed, 1);
        assert_eq!(report.seams_split, 1);
        assert_eq!(report.triangles_simplified, 0);
        assert_eq!(report.final_triangles, 24); // 24 cube triangles, stray triangle removed
    }

    #[test]
    fn test_repair_pipeline_max_profile_unresolved_defects() {
        let mut mesh = Mesh::new();
        // A subdivided planar mesh with a large boundary loop (18x18 quads -> 72 boundary vertices > 64)
        // cap_boundary_holes skips loops > 64, leaving residual boundary defects
        let n = 18;
        let mut grid = Vec::new();
        for y in 0..=n {
            let mut row = Vec::new();
            for x in 0..=n {
                row.push(mesh.add_vertex(x as f32, y as f32, 0.0));
            }
            grid.push(row);
        }

        for y in 0..n {
            for x in 0..n {
                let v00 = grid[y][x];
                let v10 = grid[y][x + 1];
                let v11 = grid[y + 1][x + 1];
                let v01 = grid[y + 1][x];
                mesh.add_triangle(v00, v10, v11);
                mesh.add_triangle(v00, v11, v01);
            }
        }

        let initial_triangles = mesh.triangle_count();
        assert_eq!(initial_triangles, 18 * 18 * 2); // 648 triangles

        // Without explicit simplify_options, RepairLevel::Max does NOT decimate
        let pipeline_nosimp = RepairPipeline::new(RepairLevel::Max);
        let report_nosimp = pipeline_nosimp.apply(&mut mesh.clone());
        assert_eq!(report_nosimp.triangles_simplified, 0);
        assert_eq!(report_nosimp.final_triangles, initial_triangles);

        // With explicit simplify_options, RepairLevel::Max simplifies
        let pipeline = RepairPipeline::new(RepairLevel::Max)
            .with_simplify_options(SimplifyOptions::with_preset(SimplifyPreset::ExtraHigh));
        let report = pipeline.apply(&mut mesh);

        assert!(report.triangles_simplified > 0);
        assert!(report.final_triangles < initial_triangles);
    }

    #[test]
    fn test_repair_pipeline_max_clean_manifold_bypasses_simplification() {
        let mut mesh = Mesh::new();
        // Construct a clean closed cube (8 vertices, 12 triangles)
        let v000 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v100 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v110 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v010 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v001 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v101 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v111 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v011 = mesh.add_vertex(0.0, 10.0, 10.0);

        // Bottom
        mesh.add_triangle(v000, v100, v110);
        mesh.add_triangle(v000, v110, v010);
        // Top
        mesh.add_triangle(v001, v111, v101);
        mesh.add_triangle(v001, v011, v111);
        // Front
        mesh.add_triangle(v000, v101, v100);
        mesh.add_triangle(v000, v001, v101);
        // Back
        mesh.add_triangle(v010, v110, v111);
        mesh.add_triangle(v010, v111, v011);
        // Left
        mesh.add_triangle(v000, v010, v011);
        mesh.add_triangle(v000, v011, v001);
        // Right
        mesh.add_triangle(v100, v101, v111);
        mesh.add_triangle(v100, v111, v110);

        // Cube is already clean 2-manifold without residual defects.
        // Under RepairLevel::Max, light repair succeeds, so simplification is bypassed.
        let pipeline = RepairPipeline::new(RepairLevel::Max);
        let report = pipeline.apply(&mut mesh);

        assert_eq!(report.triangles_simplified, 0);
        assert_eq!(report.final_triangles, 12);
    }
}
