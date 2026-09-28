pub mod cleanup;
pub mod diagnostics;
pub mod normals;
pub mod simplify;
pub mod voxel;
pub mod welding;

pub use diagnostics::MeshHealth;

pub use cleanup::{
    cap_boundary_holes, cap_boundary_holes_advanced, decouple_non_manifold_edges,
    prune_open_surface_shells, prune_orphan_islands, remove_degenerate_faces,
    remove_duplicate_faces, remove_non_manifold_sheets, split_tangent_seams, stitch_boundary_gaps,
};
pub use normals::unify_normals;
pub use simplify::{simplify_mesh, SimplifyOptions, SimplifyPreset, SymMat};
pub use voxel::voxel_remesh;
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

impl RepairReport {
    /// Merges another repair report's metrics into this report.
    pub fn merge(&mut self, other: &RepairReport) {
        self.final_vertices = other.final_vertices;
        self.final_triangles = other.final_triangles;
        self.vertices_welded += other.vertices_welded;
        self.degenerate_faces_removed += other.degenerate_faces_removed;
        self.duplicate_faces_removed += other.duplicate_faces_removed;
        self.internal_faces_removed += other.internal_faces_removed;
        self.holes_capped += other.holes_capped;
        self.islands_removed += other.islands_removed;
        self.seams_split += other.seams_split;
        self.normals_flipped += other.normals_flipped;
        self.triangles_simplified += other.triangles_simplified;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepairLevel {
    None,
    Light,
    Medium,
    Max,
    Extra,
    Ultra,
}

impl RepairLevel {
    /// Returns the next higher repair level, or None if already at Extra.
    /// Note: Ultra is a destructive volumetric reconstruction and is never auto-escalated.
    pub fn next_level(&self) -> Option<RepairLevel> {
        match self {
            RepairLevel::None => Some(RepairLevel::Light),
            RepairLevel::Light => Some(RepairLevel::Medium),
            RepairLevel::Medium => Some(RepairLevel::Max),
            RepairLevel::Max => Some(RepairLevel::Extra),
            RepairLevel::Extra => None,
            RepairLevel::Ultra => None,
        }
    }

    /// Returns the rank order of the repair level (lower rank is preferred on tie-breakers).
    pub fn rank(&self) -> u8 {
        match self {
            RepairLevel::None => 0,
            RepairLevel::Light => 1,
            RepairLevel::Medium => 2,
            RepairLevel::Max => 3,
            RepairLevel::Extra => 4,
            RepairLevel::Ultra => 5,
        }
    }
}

impl std::fmt::Display for RepairLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepairLevel::None => write!(f, "none"),
            RepairLevel::Light => write!(f, "light"),
            RepairLevel::Medium => write!(f, "medium"),
            RepairLevel::Max => write!(f, "max"),
            RepairLevel::Extra => write!(f, "extra"),
            RepairLevel::Ultra => write!(f, "ultra"),
        }
    }
}

impl std::str::FromStr for RepairLevel {
    type Err = String;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "none" | "0" | "raw" => Ok(RepairLevel::None),
            "light" | "1" | "level-1" => Ok(RepairLevel::Light),
            "medium" | "med" => Ok(RepairLevel::Medium),
            "max" | "2" | "level-2" | "full" => Ok(RepairLevel::Max),
            "extra" | "3" | "level-3" => Ok(RepairLevel::Extra),
            "ultra" | "4" | "level-4" => Ok(RepairLevel::Ultra),
            other => Err(format!(
                "Unknown repair level '{}'. Valid levels: none, light, medium, max, extra, ultra",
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
            let decoupled = decouple_non_manifold_edges(m);
            if seams > 0 || decoupled > 0 {
                compact_vertices(m);
            }
            let h_extra = cap_boundary_holes_advanced(m, 0);
            if h_extra > 0 {
                compact_vertices(m);
            }
            let n_extra = if islands > 0 || seams > 0 || decoupled > 0 || h_extra > 0 {
                unify_normals(m)
            } else {
                0
            };
            (
                w,
                deg,
                dup,
                int,
                h + h_extra,
                islands,
                seams + decoupled,
                n + n_extra,
            )
        };

        let apply_extra_pass = |m: &mut crate::mesh::Mesh,
                                weld_tol: f32,
                                min_island: usize|
         -> (usize, usize, usize, usize, usize, usize, usize, usize) {
            let (w, deg, dup, int, h, isl, s, n) = apply_medium_pass(m, weld_tol, min_island);
            let stitched = stitch_boundary_gaps(m, 0.05);
            let w_extra = if stitched > 0 {
                compact_vertices(m);
                weld_vertices(m, weld_tol)
            } else {
                0
            };
            let pruned = prune_open_surface_shells(m, 0.001);
            if pruned > 0 {
                compact_vertices(m);
            }
            let h_extra = if stitched > 0 || pruned > 0 {
                cap_boundary_holes_advanced(m, 0)
            } else {
                0
            };
            let decoupled = if stitched > 0 || h_extra > 0 {
                let d = decouple_non_manifold_edges(m);
                if d > 0 {
                    compact_vertices(m);
                }
                d
            } else {
                0
            };
            let n_extra = if stitched > 0 || pruned > 0 || h_extra > 0 || decoupled > 0 {
                compact_vertices(m);
                unify_normals(m)
            } else {
                0
            };
            (
                w + w_extra,
                deg,
                dup,
                int,
                h + h_extra + (stitched / 2),
                isl + pruned,
                s + decoupled,
                n + n_extra,
            )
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
            RepairLevel::Extra => {
                let (w, deg, dup, int, h, isl, s, n) =
                    apply_extra_pass(mesh, self.weld_tolerance, self.min_island_faces);
                total_welded += w;
                total_degenerate += deg;
                total_duplicate += dup;
                total_internal += int;
                total_holes += h;
                total_islands += isl;
                total_seams += s;
                total_normals_flipped += n;

                if let Some(ref opts) = self.simplify_options {
                    let simp = simplify_mesh(mesh, opts);
                    total_simplified += simp;
                    if simp > 0 {
                        let (w2, deg2, dup2, int2, h2, isl2, s2, n2) =
                            apply_extra_pass(mesh, self.weld_tolerance, self.min_island_faces);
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
            RepairLevel::Ultra => {
                // Cascade: run max repair first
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

                let max_health = MeshHealth::analyze(mesh);
                if max_health.is_watertight {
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
                } else {
                    let max_mesh = mesh.clone();
                    let mut voxel_mesh = mesh.clone();
                    voxel_remesh(&mut voxel_mesh, 256);
                    compact_vertices(&mut voxel_mesh);
                    let n_vox = unify_normals(&mut voxel_mesh);

                    let mut vox_simplified = 0;
                    if let Some(ref opts) = self.simplify_options {
                        let simp = simplify_mesh(&mut voxel_mesh, opts);
                        vox_simplified = simp;
                    }

                    let voxel_health = MeshHealth::analyze(&voxel_mesh);
                    if voxel_health.is_strictly_better(
                        &max_health,
                        RepairLevel::Ultra.rank(),
                        RepairLevel::Max.rank(),
                    ) {
                        *mesh = voxel_mesh;
                        total_normals_flipped += n_vox;
                        total_simplified += vox_simplified;
                    } else {
                        // Rollback to max
                        *mesh = max_mesh;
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

    /// Incrementally escalates a mesh from None to Light repair.
    pub fn escalate_to_light(&self, mesh: &mut crate::mesh::Mesh) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();
        let w = weld_vertices(mesh, self.weld_tolerance);
        let deg = remove_degenerate_faces(mesh);
        let dup = remove_duplicate_faces(mesh);
        let int = remove_non_manifold_sheets(mesh);
        let h = cap_boundary_holes(mesh, 64);
        compact_vertices(mesh);
        let n = unify_normals(mesh);
        RepairReport {
            initial_vertices,
            final_vertices: mesh.vertex_count(),
            vertices_welded: w,
            initial_triangles,
            final_triangles: mesh.triangle_count(),
            degenerate_faces_removed: deg,
            duplicate_faces_removed: dup,
            internal_faces_removed: int,
            holes_capped: h,
            islands_removed: 0,
            seams_split: 0,
            normals_flipped: n,
            triangles_simplified: 0,
        }
    }

    /// Incrementally escalates a mesh that has undergone Light repair to Medium repair
    /// (orphan island pruning and tangent seam splitting).
    pub fn escalate_to_medium(&self, mesh: &mut crate::mesh::Mesh) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();
        let islands = prune_orphan_islands(mesh, self.min_island_faces);
        if islands > 0 {
            compact_vertices(mesh);
        }
        let seams = split_tangent_seams(mesh);
        let decoupled = decouple_non_manifold_edges(mesh);
        if seams > 0 || decoupled > 0 {
            compact_vertices(mesh);
        }
        let h = cap_boundary_holes_advanced(mesh, 0);
        if h > 0 {
            compact_vertices(mesh);
        }
        let n = if islands > 0 || seams > 0 || decoupled > 0 || h > 0 {
            unify_normals(mesh)
        } else {
            0
        };
        RepairReport {
            initial_vertices,
            final_vertices: mesh.vertex_count(),
            vertices_welded: 0,
            initial_triangles,
            final_triangles: mesh.triangle_count(),
            degenerate_faces_removed: 0,
            duplicate_faces_removed: 0,
            internal_faces_removed: 0,
            holes_capped: h,
            islands_removed: islands,
            seams_split: seams + decoupled,
            normals_flipped: n,
            triangles_simplified: 0,
        }
    }

    /// Incrementally escalates a mesh that has undergone Medium repair to Max repair
    /// (advanced boundary loop hole capping).
    pub fn escalate_to_max(&self, mesh: &mut crate::mesh::Mesh) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();
        let h = cap_boundary_holes(mesh, 256);
        let n = if h > 0 {
            compact_vertices(mesh);
            unify_normals(mesh)
        } else {
            0
        };
        RepairReport {
            initial_vertices,
            final_vertices: mesh.vertex_count(),
            vertices_welded: 0,
            initial_triangles,
            final_triangles: mesh.triangle_count(),
            degenerate_faces_removed: 0,
            duplicate_faces_removed: 0,
            internal_faces_removed: 0,
            holes_capped: h,
            islands_removed: 0,
            seams_split: 0,
            normals_flipped: n,
            triangles_simplified: 0,
        }
    }

    /// Incrementally escalates a mesh that has undergone Max repair to Extra repair
    /// (adaptive boundary edge stitching across gaps and open-shell pruning).
    pub fn escalate_to_extra(&self, mesh: &mut crate::mesh::Mesh) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();
        let stitched = stitch_boundary_gaps(mesh, 0.05);
        let mut w = 0;
        if stitched > 0 {
            compact_vertices(mesh);
            w = weld_vertices(mesh, self.weld_tolerance);
        }
        let pruned = prune_open_surface_shells(mesh, 0.001);
        if pruned > 0 {
            compact_vertices(mesh);
        }
        let h_extra = if stitched > 0 || pruned > 0 {
            cap_boundary_holes_advanced(mesh, 0)
        } else {
            0
        };
        let decoupled = if stitched > 0 || h_extra > 0 {
            let d = decouple_non_manifold_edges(mesh);
            if d > 0 {
                compact_vertices(mesh);
            }
            d
        } else {
            0
        };
        let n = if stitched > 0 || pruned > 0 || h_extra > 0 || decoupled > 0 {
            compact_vertices(mesh);
            unify_normals(mesh)
        } else {
            0
        };
        RepairReport {
            initial_vertices,
            final_vertices: mesh.vertex_count(),
            vertices_welded: w,
            initial_triangles,
            final_triangles: mesh.triangle_count(),
            degenerate_faces_removed: 0,
            duplicate_faces_removed: 0,
            internal_faces_removed: 0,
            holes_capped: h_extra + (stitched / 2),
            islands_removed: pruned,
            seams_split: decoupled,
            normals_flipped: n,
            triangles_simplified: 0,
        }
    }

    /// Incrementally escalates a mesh that has undergone Extra repair to Ultra repair
    /// (volumetric Signed Distance Field reconstruction and Marching Cubes 2-manifold extraction).
    pub fn escalate_to_ultra(&self, mesh: &mut crate::mesh::Mesh) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();
        let prior_health = MeshHealth::analyze(mesh);
        if prior_health.is_watertight {
            return RepairReport {
                initial_vertices,
                final_vertices: mesh.vertex_count(),
                vertices_welded: 0,
                initial_triangles,
                final_triangles: mesh.triangle_count(),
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

        let mut voxel_mesh = mesh.clone();
        let _new_tris = voxel_remesh(&mut voxel_mesh, 256);
        compact_vertices(&mut voxel_mesh);
        let n = unify_normals(&mut voxel_mesh);

        let voxel_health = MeshHealth::analyze(&voxel_mesh);
        if voxel_health.is_strictly_better(
            &prior_health,
            RepairLevel::Ultra.rank(),
            RepairLevel::Extra.rank(),
        ) {
            *mesh = voxel_mesh;
            RepairReport {
                initial_vertices,
                final_vertices: mesh.vertex_count(),
                vertices_welded: 0,
                initial_triangles,
                final_triangles: mesh.triangle_count(),
                degenerate_faces_removed: 0,
                duplicate_faces_removed: 0,
                internal_faces_removed: 0,
                holes_capped: 0,
                islands_removed: 0,
                seams_split: 0,
                normals_flipped: n,
                triangles_simplified: 0,
            }
        } else {
            // Keep prior mesh
            RepairReport {
                initial_vertices,
                final_vertices: mesh.vertex_count(),
                vertices_welded: 0,
                initial_triangles,
                final_triangles: mesh.triangle_count(),
                degenerate_faces_removed: 0,
                duplicate_faces_removed: 0,
                internal_faces_removed: 0,
                holes_capped: 0,
                islands_removed: 0,
                seams_split: 0,
                normals_flipped: 0,
                triangles_simplified: 0,
            }
        }
    }

    /// Incrementally applies QEM polygon simplification with post-simplification realignment.
    pub fn escalate_to_simplify(
        &self,
        mesh: &mut crate::mesh::Mesh,
        options: &SimplifyOptions,
    ) -> RepairReport {
        let initial_vertices = mesh.vertex_count();
        let initial_triangles = mesh.triangle_count();
        let simp = simplify_mesh(mesh, options);
        let mut w = 0;
        let mut deg = 0;
        let mut dup = 0;
        let mut int = 0;
        let mut h = 0;
        let mut n = 0;
        if simp > 0 {
            w = weld_vertices(mesh, self.weld_tolerance);
            deg = remove_degenerate_faces(mesh);
            dup = remove_duplicate_faces(mesh);
            int = remove_non_manifold_sheets(mesh);
            h = cap_boundary_holes(mesh, 64);
            compact_vertices(mesh);
            n = unify_normals(mesh);
        }
        RepairReport {
            initial_vertices,
            final_vertices: mesh.vertex_count(),
            vertices_welded: w,
            initial_triangles,
            final_triangles: mesh.triangle_count(),
            degenerate_faces_removed: deg,
            duplicate_faces_removed: dup,
            internal_faces_removed: int,
            holes_capped: h,
            islands_removed: 0,
            seams_split: 0,
            normals_flipped: n,
            triangles_simplified: simp,
        }
    }

    /// Escalates to the given target level incrementally.
    pub fn escalate_to_level(
        &self,
        mesh: &mut crate::mesh::Mesh,
        target: RepairLevel,
    ) -> RepairReport {
        match target {
            RepairLevel::None => RepairReport {
                initial_vertices: mesh.vertex_count(),
                final_vertices: mesh.vertex_count(),
                vertices_welded: 0,
                initial_triangles: mesh.triangle_count(),
                final_triangles: mesh.triangle_count(),
                degenerate_faces_removed: 0,
                duplicate_faces_removed: 0,
                internal_faces_removed: 0,
                holes_capped: 0,
                islands_removed: 0,
                seams_split: 0,
                normals_flipped: 0,
                triangles_simplified: 0,
            },
            RepairLevel::Light => self.escalate_to_light(mesh),
            RepairLevel::Medium => self.escalate_to_medium(mesh),
            RepairLevel::Max => self.escalate_to_max(mesh),
            RepairLevel::Extra => self.escalate_to_extra(mesh),
            RepairLevel::Ultra => self.escalate_to_ultra(mesh),
        }
    }
}

/// Helper checking if mesh has open (degree 1) or non-manifold (degree >= 3) edges.
pub fn has_residual_defects(mesh: &crate::mesh::Mesh) -> bool {
    !MeshHealth::analyze(mesh).is_watertight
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

    #[test]
    fn test_repair_level_progression() {
        assert_eq!(RepairLevel::None.next_level(), Some(RepairLevel::Light));
        assert_eq!(RepairLevel::Light.next_level(), Some(RepairLevel::Medium));
        assert_eq!(RepairLevel::Medium.next_level(), Some(RepairLevel::Max));
        assert_eq!(RepairLevel::Max.next_level(), Some(RepairLevel::Extra));
        // Ultra is excluded from automatic escalation: Extra is the terminal level
        assert_eq!(RepairLevel::Extra.next_level(), None);
        assert_eq!(RepairLevel::Ultra.next_level(), None);
    }

    #[test]
    fn test_repair_report_merge() {
        let mut r1 = RepairReport {
            initial_vertices: 10,
            final_vertices: 8,
            vertices_welded: 2,
            initial_triangles: 10,
            final_triangles: 9,
            degenerate_faces_removed: 1,
            ..Default::default()
        };
        let r2 = RepairReport {
            initial_vertices: 8,
            final_vertices: 6,
            holes_capped: 1,
            islands_removed: 2,
            final_triangles: 8,
            ..Default::default()
        };
        r1.merge(&r2);
        assert_eq!(r1.initial_vertices, 10);
        assert_eq!(r1.final_vertices, 6);
        assert_eq!(r1.vertices_welded, 2);
        assert_eq!(r1.degenerate_faces_removed, 1);
        assert_eq!(r1.holes_capped, 1);
        assert_eq!(r1.islands_removed, 2);
    }

    #[test]
    fn test_incremental_escalation() {
        let mut mesh = Mesh::new();
        // A main cube plus an isolated single triangle (orphan island with 1 face)
        let v000 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v100 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v110 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v010 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v001 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v101 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v111 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v011 = mesh.add_vertex(0.0, 10.0, 10.0);

        mesh.add_triangle(v000, v100, v110);
        mesh.add_triangle(v000, v110, v010);
        mesh.add_triangle(v001, v111, v101);
        mesh.add_triangle(v001, v011, v111);
        mesh.add_triangle(v000, v101, v100);
        mesh.add_triangle(v000, v001, v101);
        mesh.add_triangle(v010, v110, v111);
        mesh.add_triangle(v010, v111, v011);
        mesh.add_triangle(v000, v010, v011);
        mesh.add_triangle(v000, v011, v001);
        mesh.add_triangle(v100, v101, v111);
        mesh.add_triangle(v100, v111, v110);

        // Orphan island: 3 new vertices, 1 face
        let i0 = mesh.add_vertex(50.0, 50.0, 50.0);
        let i1 = mesh.add_vertex(51.0, 50.0, 50.0);
        let i2 = mesh.add_vertex(50.0, 51.0, 50.0);
        mesh.add_triangle(i0, i1, i2);

        let pipeline = RepairPipeline::new(RepairLevel::Light);
        let r_light = pipeline.apply(&mut mesh);
        assert_eq!(r_light.islands_removed, 0); // Light doesn't remove islands
        assert_eq!(mesh.triangle_count(), 13);
        assert!(!MeshHealth::analyze(&mesh).is_watertight);

        // Incremental escalate to medium
        let r_med = pipeline.escalate_to_medium(&mut mesh);
        assert_eq!(r_med.islands_removed, 1);
        assert_eq!(mesh.triangle_count(), 12);
        assert!(MeshHealth::analyze(&mesh).is_watertight);
    }

    #[test]
    fn test_incremental_escalate_to_extra() {
        let mut mesh = Mesh::new();
        // Two adjacent quads with 0.02 seam gap
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v2, v3);

        let v4 = mesh.add_vertex(1.02, 0.0, 0.0);
        let v5 = mesh.add_vertex(2.02, 0.0, 0.0);
        let v6 = mesh.add_vertex(2.02, 1.0, 0.0);
        let v7 = mesh.add_vertex(1.02, 1.0, 0.0);
        mesh.add_triangle(v4, v5, v6);
        mesh.add_triangle(v4, v6, v7);

        let pipeline = RepairPipeline::new(RepairLevel::Extra);
        let report = pipeline.escalate_to_extra(&mut mesh);
        assert_eq!(mesh.triangle_count(), 6);
        assert!(report.holes_capped > 0);
    }

    #[test]
    fn test_incremental_escalate_to_simplify() {
        let mut mesh = Mesh::new();
        // A subdivided planar mesh (10x10 quads -> 200 triangles)
        let n = 10;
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
        let init_tris = mesh.triangle_count();
        let pipeline = RepairPipeline::new(RepairLevel::Max);
        let opts = SimplifyOptions::with_preset(SimplifyPreset::High);
        let report = pipeline.escalate_to_simplify(&mut mesh, &opts);
        assert!(report.triangles_simplified > 0);
        assert!(mesh.triangle_count() < init_tris);
    }

    #[test]
    fn test_explicit_escalate_to_ultra() {
        let mut mesh = Mesh::new();
        // A cube missing 1 face (open, non-manifold)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v5 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v6 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v7 = mesh.add_vertex(0.0, 10.0, 10.0);

        mesh.add_triangle(v0, v2, v1);
        mesh.add_triangle(v0, v3, v2);
        mesh.add_triangle(v0, v1, v5);
        mesh.add_triangle(v0, v5, v4);
        mesh.add_triangle(v3, v6, v2);
        mesh.add_triangle(v3, v7, v6);
        mesh.add_triangle(v0, v4, v7);
        mesh.add_triangle(v0, v7, v3);
        mesh.add_triangle(v1, v2, v6);
        mesh.add_triangle(v1, v6, v5);

        let pipeline = RepairPipeline::new(RepairLevel::Ultra);
        let report = pipeline.apply(&mut mesh);
        assert!(report.final_triangles > 0);
        let health = MeshHealth::analyze(&mesh);
        assert!(health.is_watertight);
        assert_eq!(health.open_edges, 0);
        assert_eq!(health.non_manifold_edges, 0);
    }

    #[test]
    fn test_repair_level_rank() {
        assert!(RepairLevel::None.rank() < RepairLevel::Light.rank());
        assert!(RepairLevel::Light.rank() < RepairLevel::Medium.rank());
        assert!(RepairLevel::Medium.rank() < RepairLevel::Max.rank());
        assert!(RepairLevel::Max.rank() < RepairLevel::Extra.rank());
        assert!(RepairLevel::Extra.rank() < RepairLevel::Ultra.rank());
    }

    #[test]
    fn test_ultra_cascades_and_preserves_max_if_watertight() {
        let mut mesh = Mesh::new();
        // A cube missing 1 face (planar hole)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v5 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v6 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v7 = mesh.add_vertex(0.0, 10.0, 10.0);

        mesh.add_triangle(v0, v2, v1);
        mesh.add_triangle(v0, v3, v2);
        mesh.add_triangle(v0, v1, v5);
        mesh.add_triangle(v0, v5, v4);
        mesh.add_triangle(v3, v6, v2);
        mesh.add_triangle(v3, v7, v6);
        mesh.add_triangle(v0, v4, v7);
        mesh.add_triangle(v0, v7, v3);
        mesh.add_triangle(v1, v2, v6);
        mesh.add_triangle(v1, v6, v5);
        assert_eq!(mesh.triangle_count(), 10);

        let pipeline = RepairPipeline::new(RepairLevel::Ultra);
        let report = pipeline.apply(&mut mesh);
        assert!(report.holes_capped > 0);
        // Because max repair made it watertight, voxel remeshing (which creates thousands of faces) was bypassed!
        assert_eq!(mesh.triangle_count(), 12);
        let health = MeshHealth::analyze(&mesh);
        assert!(health.is_watertight);
    }

    #[test]
    fn test_escalate_to_ultra_skips_if_already_watertight() {
        let mut mesh = Mesh::new();
        // A complete watertight cube (12 triangles)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v5 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v6 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v7 = mesh.add_vertex(0.0, 10.0, 10.0);

        mesh.add_triangle(v0, v2, v1);
        mesh.add_triangle(v0, v3, v2);
        mesh.add_triangle(v0, v1, v5);
        mesh.add_triangle(v0, v5, v4);
        mesh.add_triangle(v3, v6, v2);
        mesh.add_triangle(v3, v7, v6);
        mesh.add_triangle(v0, v4, v7);
        mesh.add_triangle(v0, v7, v3);
        mesh.add_triangle(v1, v2, v6);
        mesh.add_triangle(v1, v6, v5);
        mesh.add_triangle(v4, v5, v6);
        mesh.add_triangle(v4, v6, v7);
        assert_eq!(mesh.triangle_count(), 12);

        let pipeline = RepairPipeline::new(RepairLevel::Ultra);
        let report = pipeline.escalate_to_ultra(&mut mesh);
        assert_eq!(report.final_triangles, 12);
        assert_eq!(mesh.triangle_count(), 12);
    }
}

