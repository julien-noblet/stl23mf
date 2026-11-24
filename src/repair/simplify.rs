//! Mesh simplification using Quadric Error Metrics (QEM).
//!
//! Adapted from PrusaSlicer (version 3.0.0-alpha, GNU AGPL-3.0),
//! developed by Prusa Research a.s.
//!
//! Theoretical foundations:
//! - Michael Garland and Paul S. Heckbert, "Surface Simplification Using Quadric Error Metrics",
//!   ACM SIGGRAPH 1997.
//! - Sven Forstmann, "Fast Quadric Mesh Simplification".

use std::collections::BinaryHeap;
use std::ops::AddAssign;
use std::str::FromStr;

use rayon::prelude::*;

use crate::mesh::{Mesh, Vertex};

/// Preset detail levels mapping to maximum quadric error tolerances (in mm).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SimplifyPreset {
    #[default]
    ExtraHigh,
    High,
    Medium,
    Low,
    ExtraLow,
}

impl SimplifyPreset {
    /// Return the maximum quadric error distance threshold for this preset.
    pub fn max_error(self) -> f64 {
        match self {
            SimplifyPreset::ExtraHigh => 1e-3, // 0.001 mm
            SimplifyPreset::High => 1e-2,      // 0.01 mm
            SimplifyPreset::Medium => 0.1,     // 0.1 mm
            SimplifyPreset::Low => 0.5,        // 0.5 mm
            SimplifyPreset::ExtraLow => 1.0,   // 1.0 mm
        }
    }
}

impl FromStr for SimplifyPreset {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().replace('_', "-").as_str() {
            "extra-high" | "extrahigh" => Ok(SimplifyPreset::ExtraHigh),
            "high" => Ok(SimplifyPreset::High),
            "medium" | "med" => Ok(SimplifyPreset::Medium),
            "low" => Ok(SimplifyPreset::Low),
            "extra-low" | "extralow" => Ok(SimplifyPreset::ExtraLow),
            other => Err(format!(
                "Unknown simplify preset '{}'. Valid presets: extra-high, high, medium, low, extra-low",
                other
            )),
        }
    }
}

/// Options controlling mesh decimation.
#[derive(Debug, Clone)]
pub struct SimplifyOptions {
    /// Target detail preset (defaults to ExtraHigh if enabled without explicit preset).
    pub preset: Option<SimplifyPreset>,
    /// Explicit maximum error threshold (overrides preset if set).
    pub max_error: Option<f64>,
    /// Decimation percentage (0.0 to 100.0%).
    pub decimate_ratio: Option<f32>,
}

impl Default for SimplifyOptions {
    fn default() -> Self {
        Self {
            preset: Some(SimplifyPreset::ExtraHigh),
            max_error: None,
            decimate_ratio: None,
        }
    }
}

impl SimplifyOptions {
    pub fn with_preset(preset: SimplifyPreset) -> Self {
        Self {
            preset: Some(preset),
            max_error: None,
            decimate_ratio: None,
        }
    }

    pub fn with_decimate_ratio(ratio: f32) -> Self {
        Self {
            preset: None,
            max_error: None,
            decimate_ratio: Some(ratio.clamp(0.0, 100.0)),
        }
    }
}

/// Symmetric 4x4 quadric matrix represented by 10 independent upper-triangular coefficients:
///
/// | m0  m1  m2  m3 |
/// | m1  m4  m5  m6 |
/// | m2  m5  m7  m8 |
/// | m3  m6  m8  m9 |
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SymMat {
    pub m: [f64; 10],
}

impl SymMat {
    pub const ZERO: Self = Self { m: [0.0; 10] };

    /// Construct a quadric matrix from plane coefficients: ax + by + cz + d = 0.
    pub fn from_plane(a: f64, b: f64, c: f64, d: f64) -> Self {
        Self {
            m: [
                a * a,
                a * b,
                a * c,
                a * d,
                b * b,
                b * c,
                b * d,
                c * c,
                c * d,
                d * d,
            ],
        }
    }

    /// Compute 3x3 determinant from 9 matrix indices.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn det(
        &self,
        a11: usize,
        a12: usize,
        a13: usize,
        a21: usize,
        a22: usize,
        a23: usize,
        a31: usize,
        a32: usize,
        a33: usize,
    ) -> f64 {
        let m = &self.m;
        m[a11] * m[a22] * m[a33] + m[a13] * m[a21] * m[a32] + m[a12] * m[a23] * m[a31]
            - m[a13] * m[a22] * m[a31]
            - m[a11] * m[a23] * m[a32]
            - m[a12] * m[a21] * m[a33]
    }

    /// Top-left 3x3 submatrix determinant.
    #[inline]
    pub fn det3(&self) -> f64 {
        self.det(0, 1, 2, 1, 4, 5, 2, 5, 7)
    }

    /// Evaluate quadric error v^T * Q * v for a 3D vertex position.
    #[inline]
    pub fn vertex_error(&self, x: f64, y: f64, z: f64) -> f64 {
        let m = &self.m;
        m[0] * x * x
            + 2.0 * m[1] * x * y
            + 2.0 * m[2] * x * z
            + 2.0 * m[3] * x
            + m[4] * y * y
            + 2.0 * m[5] * y * z
            + 2.0 * m[6] * y
            + m[7] * z * z
            + 2.0 * m[8] * z
            + m[9]
    }
}

impl AddAssign for SymMat {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        for i in 0..10 {
            self.m[i] += rhs.m[i];
        }
    }
}

/// Compute optimal collapsed vertex position from combined quadric matrix.
///
/// Solves Q * v = -b using Cramer's rule. If the determinant is near zero (singular),
/// evaluates v1, v2, and midpoint (v1+v2)/2 and returns the point with minimum error.
pub fn calculate_optimal_vertex(q: &SymMat, v1: [f64; 3], v2: [f64; 3]) -> ([f64; 3], f64) {
    let det = q.det3();
    const EPS: f64 = 1e-12;

    if det.abs() > EPS {
        let det_1 = -1.0 / det;
        let det_x = q.det(1, 2, 3, 4, 5, 6, 5, 7, 8);
        let det_y = q.det(0, 2, 3, 1, 5, 6, 2, 7, 8);
        let det_z = q.det(0, 1, 3, 1, 4, 6, 2, 5, 8);
        let opt = [det_1 * det_x, -det_1 * det_y, det_1 * det_z];
        let err = q.vertex_error(opt[0], opt[1], opt[2]);
        (opt, err.max(0.0))
    } else {
        // Fallback: test endpoints and midpoint
        let vm = [
            (v1[0] + v2[0]) * 0.5,
            (v1[1] + v2[1]) * 0.5,
            (v1[2] + v2[2]) * 0.5,
        ];
        let e1 = q.vertex_error(v1[0], v1[1], v1[2]);
        let e2 = q.vertex_error(v2[0], v2[1], v2[2]);
        let em = q.vertex_error(vm[0], vm[1], vm[2]);

        if e1 <= e2 && e1 <= em {
            (v1, e1.max(0.0))
        } else if e2 <= em {
            (v2, e2.max(0.0))
        } else {
            (vm, em.max(0.0))
        }
    }
}

/// Candidate edge collapse entry in the priority queue.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CandidateCollapse {
    cost: f64,
    v1: usize,
    v2: usize,
    epoch1: usize,
    epoch2: usize,
}

impl Eq for CandidateCollapse {}

impl PartialOrd for CandidateCollapse {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CandidateCollapse {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Reverse ordering so BinaryHeap acts as a min-heap
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(std::cmp::Ordering::Equal)
    }
}

/// Simplify a mesh using Quadric Error Metric (QEM) edge collapse.
///
/// Returns the number of triangles removed during decimation.
pub fn simplify_mesh(mesh: &mut Mesh, options: &SimplifyOptions) -> usize {
    let initial_triangles = mesh.triangle_count();
    if initial_triangles < 4 {
        return 0;
    }

    // A mesh must have its coincident vertices welded before QEM simplification;
    // otherwise every triangle is disconnected and will collapse to zero error.
    if mesh.vertex_count() > mesh.triangle_count() {
        crate::repair::welding::weld_vertices(mesh, 1e-4);
        crate::repair::welding::compact_vertices(mesh);
    }

    // Determine target triangle count
    let target_triangles = if let Some(ratio) = options.decimate_ratio {
        let r = ratio.clamp(0.0, 100.0) as f64;
        let count = ((initial_triangles as f64) * (100.0 - r) / 100.0).round() as usize;
        count.max(4)
    } else {
        0 // No explicit count limit, bounded only by max_error
    };

    // Determine maximum allowed error
    let max_error = options
        .max_error
        .or_else(|| options.preset.map(|p| p.max_error()))
        .unwrap_or(f64::MAX);

    let num_verts = mesh.vertex_count();
    let mut vert_coords: Vec<[f64; 3]> = mesh
        .vertices
        .par_iter()
        .map(|v| [v.x as f64, v.y as f64, v.z as f64])
        .collect();

    let mut vert_quadrics = vec![SymMat::ZERO; num_verts];
    let mut vert_epochs = vec![0usize; num_verts];
    let mut vert_deleted = vec![false; num_verts];

    // Compute triangle planes, normals, and quadric matrices in parallel
    let face_data: Vec<(Option<[usize; 3]>, [f64; 3], Option<SymMat>)> = mesh
        .triangles
        .par_iter()
        .map(|tri| {
            let (u, v, w) = (tri.v1 as usize, tri.v2 as usize, tri.v3 as usize);
            if u >= num_verts || v >= num_verts || w >= num_verts || u == v || v == w || u == w {
                return (None, [0.0, 0.0, 0.0], None);
            }

            let p0 = vert_coords[u];
            let p1 = vert_coords[v];
            let p2 = vert_coords[w];

            let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let normal = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let len =
                (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();

            if len > 1e-12 {
                let n = [normal[0] / len, normal[1] / len, normal[2] / len];
                let d = -(n[0] * p0[0] + n[1] * p0[1] + n[2] * p0[2]);
                let q = SymMat::from_plane(n[0], n[1], n[2], d);
                (Some([u, v, w]), n, Some(q))
            } else {
                (None, [0.0, 0.0, 0.0], None)
            }
        })
        .collect();

    // Build incident face adjacency and accumulate vertex quadrics
    let mut vert_faces = vec![Vec::new(); num_verts];
    let mut faces: Vec<Option<[usize; 3]>> = Vec::with_capacity(initial_triangles);
    let mut face_normals: Vec<[f64; 3]> = Vec::with_capacity(initial_triangles);

    for (t_idx, (face, normal, q_opt)) in face_data.into_iter().enumerate() {
        if let (Some([u, v, w]), Some(q)) = (face, q_opt) {
            vert_quadrics[u] += q;
            vert_quadrics[v] += q;
            vert_quadrics[w] += q;

            vert_faces[u].push(t_idx);
            vert_faces[v].push(t_idx);
            vert_faces[w].push(t_idx);

            faces.push(Some([u, v, w]));
            face_normals.push(normal);
        } else {
            faces.push(None);
            face_normals.push([0.0, 0.0, 0.0]);
        }
    }

    // Identify initial edge counts to detect boundary and non-manifold edges
    let mut initial_edge_counts: std::collections::HashMap<(usize, usize), usize> =
        std::collections::HashMap::new();
    for tri_opt in &faces {
        if let Some([u, v, w]) = *tri_opt {
            for &(a, b) in &[
                (u.min(v), u.max(v)),
                (v.min(w), v.max(w)),
                (w.min(u), w.max(u)),
            ] {
                *initial_edge_counts.entry((a, b)).or_default() += 1;
            }
        }
    }

    // Vertices incident to boundary (degree 1) or non-manifold (degree >= 3) edges are locked
    let mut vert_locked = vec![false; num_verts];
    for (&(a, b), &count) in &initial_edge_counts {
        if count != 2 {
            vert_locked[a] = true;
            vert_locked[b] = true;
        }
    }

    // Helper to evaluate and push candidate collapse
    let eval_candidate = |u: usize,
                          v: usize,
                          vert_quadrics: &[SymMat],
                          vert_coords: &[[f64; 3]],
                          vert_epochs: &[usize]|
     -> Option<CandidateCollapse> {
        let (v1, v2) = if u < v { (u, v) } else { (v, u) };
        let mut q = vert_quadrics[v1];
        q += vert_quadrics[v2];
        let (_opt, cost) = calculate_optimal_vertex(&q, vert_coords[v1], vert_coords[v2]);
        Some(CandidateCollapse {
            cost,
            v1,
            v2,
            epoch1: vert_epochs[v1],
            epoch2: vert_epochs[v2],
        })
    };

    // Evaluate initial edge collapse candidates in parallel
    let initial_candidates: Vec<CandidateCollapse> = faces
        .par_iter()
        .filter_map(|tri_opt| *tri_opt)
        .flat_map_iter(|[u, v, w]| [(u, v), (v, w), (w, u)])
        .filter_map(|(v1, v2)| eval_candidate(v1, v2, &vert_quadrics, &vert_coords, &vert_epochs))
        .filter(|cand| cand.cost <= max_error)
        .collect();

    let mut heap = BinaryHeap::from(initial_candidates);

    let mut current_triangles = faces.iter().filter(|f| f.is_some()).count();

    // Iterative collapse loop
    while let Some(CandidateCollapse {
        cost,
        v1,
        v2,
        epoch1,
        epoch2,
    }) = heap.pop()
    {
        if current_triangles <= target_triangles && target_triangles > 0 {
            break;
        }
        if cost > max_error {
            break;
        }

        // Check if candidate is stale or if vertices are deleted
        if vert_deleted[v1]
            || vert_deleted[v2]
            || vert_epochs[v1] != epoch1
            || vert_epochs[v2] != epoch2
        {
            continue;
        }

        // Locked vertices: any vertex incident to boundary (degree 1) or non-manifold (degree >= 3)
        // edges is locked to prevent altering boundary or seam topology.
        if vert_locked[v1] || vert_locked[v2] {
            continue;
        }

        // Safe 2-manifold edge collapse:
        // Must be shared by exactly 2 triangles (the two triangles being collapsed).
        // Boundary edges (shared_count == 1) are preserved to prevent shrinking the silhouette or deleting the model.
        // Non-manifold edges (shared_count > 2) are preserved to avoid ambiguous topological changes.
        let shared_count = vert_faces[v1]
            .iter()
            .filter(|&t| vert_faces[v2].contains(t))
            .count();
        if shared_count != 2 {
            continue;
        }

        // Link Condition for 2-manifold interior edge (v1, v2):
        // The intersection of the 1-ring neighbor vertices of v1 and v2 must be exactly
        // the 2 opposite vertices of the 2 shared triangles.
        let mut v1_nbrs = std::collections::HashSet::new();
        for &t_idx in &vert_faces[v1] {
            if let Some(tri) = faces[t_idx] {
                for &v in &tri {
                    if v != v1 && v != v2 {
                        v1_nbrs.insert(v);
                    }
                }
            }
        }
        let mut common_nbrs = 0;
        for &t_idx in &vert_faces[v2] {
            if let Some(tri) = faces[t_idx] {
                for &v in &tri {
                    if v != v1 && v != v2 && v1_nbrs.remove(&v) {
                        common_nbrs += 1;
                    }
                }
            }
        }
        if common_nbrs != 2 {
            continue;
        }

        let mut q_sum = vert_quadrics[v1];
        q_sum += vert_quadrics[v2];
        let (opt_pos, _opt_cost) =
            calculate_optimal_vertex(&q_sum, vert_coords[v1], vert_coords[v2]);

        // Topological safety checks:
        // 1. Normal flipping protection: check all triangles incident to v1 or v2
        let mut valid_collapse = true;

        let check_flips = |v_from: usize, v_other: usize, opt_p: [f64; 3]| -> bool {
            for &t_idx in &vert_faces[v_from] {
                if let Some(tri) = faces[t_idx] {
                    // Skip triangles that contain both v1 and v2 (they will be collapsed)
                    if (tri[0] == v_from || tri[1] == v_from || tri[2] == v_from)
                        && (tri[0] == v_other || tri[1] == v_other || tri[2] == v_other)
                    {
                        continue;
                    }

                    // Vertex indices of this triangle with v_from replaced by opt_p
                    let p0 = if tri[0] == v_from {
                        opt_p
                    } else {
                        vert_coords[tri[0]]
                    };
                    let p1 = if tri[1] == v_from {
                        opt_p
                    } else {
                        vert_coords[tri[1]]
                    };
                    let p2 = if tri[2] == v_from {
                        opt_p
                    } else {
                        vert_coords[tri[2]]
                    };

                    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
                    let new_n = [
                        e1[1] * e2[2] - e1[2] * e2[1],
                        e1[2] * e2[0] - e1[0] * e2[2],
                        e1[0] * e2[1] - e1[1] * e2[0],
                    ];
                    let len =
                        (new_n[0] * new_n[0] + new_n[1] * new_n[1] + new_n[2] * new_n[2]).sqrt();
                    if len < 1e-12 {
                        // Collapse would create a degenerate face
                        return false;
                    }

                    let norm_new = [new_n[0] / len, new_n[1] / len, new_n[2] / len];
                    let old_n = face_normals[t_idx];
                    let dot =
                        norm_new[0] * old_n[0] + norm_new[1] * old_n[1] + norm_new[2] * old_n[2];
                    // PrusaSlicer threshold: dot >= 0.2 (approx 80 degrees)
                    if dot < 0.2 {
                        return false;
                    }
                }
            }
            true
        };

        if !check_flips(v1, v2, opt_pos) || !check_flips(v2, v1, opt_pos) {
            valid_collapse = false;
        }

        if !valid_collapse {
            continue;
        }

        // Execute collapse: keep v1, merge v2 into v1
        vert_coords[v1] = opt_pos;
        vert_quadrics[v1] = q_sum;
        vert_epochs[v1] += 1;
        vert_deleted[v2] = true;

        // Collect all incident faces
        let mut incident = std::mem::take(&mut vert_faces[v1]);
        incident.extend_from_slice(&vert_faces[v2]);
        incident.sort_unstable();
        incident.dedup();

        let mut updated_incident = Vec::with_capacity(incident.len());

        for t_idx in incident {
            if let Some(mut tri) = faces[t_idx] {
                // If triangle contains both v1 and v2, it collapses into an edge/point
                let has_v1 = tri[0] == v1 || tri[1] == v1 || tri[2] == v1;
                let has_v2 = tri[0] == v2 || tri[1] == v2 || tri[2] == v2;

                if has_v1 && has_v2 {
                    faces[t_idx] = None;
                    current_triangles = current_triangles.saturating_sub(1);
                    let w = if tri[0] != v1 && tri[0] != v2 {
                        tri[0]
                    } else if tri[1] != v1 && tri[1] != v2 {
                        tri[1]
                    } else {
                        tri[2]
                    };
                    vert_faces[w].retain(|&idx| idx != t_idx);
                    continue;
                }

                // Replace v2 with v1
                if tri[0] == v2 {
                    tri[0] = v1;
                }
                if tri[1] == v2 {
                    tri[1] = v1;
                }
                if tri[2] == v2 {
                    tri[2] = v1;
                }

                // If triangle collapsed into degenerate indices
                if tri[0] == tri[1] || tri[1] == tri[2] || tri[2] == tri[0] {
                    faces[t_idx] = None;
                    current_triangles = current_triangles.saturating_sub(1);
                    continue;
                }

                // Update face normal
                let p0 = vert_coords[tri[0]];
                let p1 = vert_coords[tri[1]];
                let p2 = vert_coords[tri[2]];
                let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
                let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
                let normal = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                let len =
                    (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
                if len > 1e-12 {
                    face_normals[t_idx] = [normal[0] / len, normal[1] / len, normal[2] / len];
                    faces[t_idx] = Some(tri);
                    updated_incident.push(t_idx);
                } else {
                    faces[t_idx] = None;
                    current_triangles = current_triangles.saturating_sub(1);
                }
            }
        }

        vert_faces[v1] = updated_incident;
        vert_faces[v2].clear();

        // Push new candidates for edges incident to v1
        for &t_idx in &vert_faces[v1] {
            if let Some(tri) = faces[t_idx] {
                for &neighbor in &[tri[0], tri[1], tri[2]] {
                    if neighbor != v1 && !vert_deleted[neighbor] {
                        if let Some(cand) =
                            eval_candidate(v1, neighbor, &vert_quadrics, &vert_coords, &vert_epochs)
                        {
                            if cand.cost <= max_error {
                                heap.push(cand);
                            }
                        }
                    }
                }
            }
        }
    }

    // Reconstruct mesh: compact vertices and triangles
    let mut old_to_new = vec![None; num_verts];
    let mut new_vertices = Vec::new();

    for (old_idx, &deleted) in vert_deleted.iter().enumerate() {
        if !deleted && !vert_faces[old_idx].is_empty() {
            let new_idx = new_vertices.len();
            old_to_new[old_idx] = Some(new_idx);
            let coords = vert_coords[old_idx];
            new_vertices.push(Vertex::new(
                coords[0] as f32,
                coords[1] as f32,
                coords[2] as f32,
            ));
        }
    }

    let mut new_triangles = Vec::new();
    for [u, v, w] in faces.into_iter().flatten() {
        if let (Some(nu), Some(nv), Some(nw)) = (old_to_new[u], old_to_new[v], old_to_new[w]) {
            if nu != nv && nv != nw && nw != nu {
                new_triangles.push(crate::mesh::Triangle::new(nu as u32, nv as u32, nw as u32));
            }
        }
    }

    let final_triangles = new_triangles.len();
    mesh.vertices = new_vertices;
    mesh.triangles = new_triangles;

    initial_triangles.saturating_sub(final_triangles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symmat_plane_and_det() {
        // Plane z = 0 -> 0x + 0y + 1z + 0 = 0
        let q = SymMat::from_plane(0.0, 0.0, 1.0, 0.0);
        assert_eq!(q.m[7], 1.0); // c*c
        assert_eq!(q.vertex_error(5.0, 3.0, 2.0), 4.0); // z^2 = 4

        // Plane x = 0 -> 1x + 0y + 0z + 0 = 0
        let qx = SymMat::from_plane(1.0, 0.0, 0.0, 0.0);
        let mut q_sum = q;
        q_sum += qx;
        assert_eq!(q_sum.vertex_error(2.0, 1.0, 3.0), 4.0 + 9.0); // x^2 + z^2
    }

    #[test]
    fn test_optimal_vertex_calculation() {
        // Three orthogonal planes meeting at (1, 2, 3)
        // x - 1 = 0
        let q1 = SymMat::from_plane(1.0, 0.0, 0.0, -1.0);
        // y - 2 = 0
        let q2 = SymMat::from_plane(0.0, 1.0, 0.0, -2.0);
        // z - 3 = 0
        let q3 = SymMat::from_plane(0.0, 0.0, 1.0, -3.0);

        let mut q = q1;
        q += q2;
        q += q3;

        let (opt, err) = calculate_optimal_vertex(&q, [0.0, 0.0, 0.0], [5.0, 5.0, 5.0]);
        assert!((opt[0] - 1.0).abs() < 1e-6);
        assert!((opt[1] - 2.0).abs() < 1e-6);
        assert!((opt[2] - 3.0).abs() < 1e-6);
        assert!(err < 1e-6);
    }

    #[test]
    fn test_simplify_cube() {
        let mut mesh = Mesh::new();
        // Construct a cube (8 vertices, 12 triangles)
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

        assert_eq!(mesh.triangle_count(), 12);

        // With ExtraHigh preset (0.001 mm), a perfect cube without redundant planar splits
        // will preserve its geometric volume, bounding box, and watertightness
        let options = SimplifyOptions::with_preset(SimplifyPreset::ExtraHigh);
        let _removed = simplify_mesh(&mut mesh, &options);
        assert_eq!(mesh.triangle_count(), 12);
        assert!(crate::repair::diagnostics::MeshHealth::analyze(&mesh).is_watertight);
        let (min, max) = mesh.bounding_box().unwrap();
        assert_eq!(min, [0.0, 0.0, 0.0]);
        assert_eq!(max, [10.0, 10.0, 10.0]);
    }

    #[test]
    fn test_simplify_subdivided_plane() {
        let mut mesh = Mesh::new();
        // 3x3 grid of coplanar quads (18 triangles)
        let mut grid = Vec::new();
        for y in 0..4 {
            let mut row = Vec::new();
            for x in 0..4 {
                row.push(mesh.add_vertex(x as f32 * 5.0, y as f32 * 5.0, 0.0));
            }
            grid.push(row);
        }

        for y in 0..3 {
            for x in 0..3 {
                let v00 = grid[y][x];
                let v10 = grid[y][x + 1];
                let v11 = grid[y + 1][x + 1];
                let v01 = grid[y + 1][x];
                mesh.add_triangle(v00, v10, v11);
                mesh.add_triangle(v00, v11, v01);
            }
        }

        assert_eq!(mesh.triangle_count(), 18);

        // Planar triangles have zero quadric error when collapsed!
        let options = SimplifyOptions::with_preset(SimplifyPreset::ExtraHigh);
        let removed = simplify_mesh(&mut mesh, &options);

        assert!(removed > 0);
        assert!(mesh.triangle_count() < 18);
    }

    #[test]
    fn test_presets_parsing() {
        assert_eq!(
            "extra-high".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::ExtraHigh
        );
        assert_eq!(
            "high".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::High
        );
        assert_eq!(
            "medium".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::Medium
        );
        assert_eq!(
            "low".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::Low
        );
        assert_eq!(
            "extra-low".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::ExtraLow
        );
        assert!("invalid".parse::<SimplifyPreset>().is_err());
    }

    #[test]
    fn test_decimate_ratio_target() {
        let mut mesh = Mesh::new();
        // Create an 8x8 planar grid (128 triangles)
        let mut grid = Vec::new();
        for y in 0..9 {
            let mut row = Vec::new();
            for x in 0..9 {
                row.push(mesh.add_vertex(x as f32, y as f32, 0.0));
            }
            grid.push(row);
        }

        for y in 0..8 {
            for x in 0..8 {
                let v00 = grid[y][x];
                let v10 = grid[y][x + 1];
                let v11 = grid[y + 1][x + 1];
                let v01 = grid[y + 1][x];
                mesh.add_triangle(v00, v10, v11);
                mesh.add_triangle(v00, v11, v01);
            }
        }

        assert_eq!(mesh.triangle_count(), 128);

        // Request 50% decimation
        let options = SimplifyOptions::with_decimate_ratio(50.0);
        let removed = simplify_mesh(&mut mesh, &options);

        assert!(removed > 0);
        // Triangle count should be reduced to approximately 50% (around 64)
        assert!(mesh.triangle_count() <= 68 && mesh.triangle_count() >= 60);
    }

    #[test]
    fn test_simplify_locks_boundary_and_non_manifold_vertices() {
        let mut mesh = Mesh::new();
        // A single quad (2 triangles sharing an interior diagonal):
        // All 4 vertices are incident to boundary edges (degree 1).
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v2, v3);

        // Since all 4 vertices are incident to boundary edges (degree 1),
        // they are locked, so the diagonal (v0, v2) cannot be collapsed.
        let options = SimplifyOptions::with_preset(SimplifyPreset::ExtraLow);
        let removed = simplify_mesh(&mut mesh, &options);
        assert_eq!(removed, 0);
        assert_eq!(mesh.triangle_count(), 2);
    }

    #[test]
    fn test_optimal_vertex_singular_quadric_fallbacks() {
        // Single plane z = 0 -> det3() == 0 (singular)
        let q = SymMat::from_plane(0.0, 0.0, 1.0, 0.0);
        assert!(q.det3().abs() < 1e-12);

        // Case 1: v1 has lowest error (z=0 vs z=2)
        let (p_v1, e_v1) = calculate_optimal_vertex(&q, [0.0, 0.0, 0.0], [1.0, 0.0, 2.0]);
        assert_eq!(p_v1, [0.0, 0.0, 0.0]);
        assert!(e_v1 < 1e-12);

        // Case 2: v2 has lowest error
        let (p_v2, e_v2) = calculate_optimal_vertex(&q, [0.0, 0.0, 3.0], [1.0, 0.0, 0.5]);
        assert_eq!(p_v2, [1.0, 0.0, 0.5]);
        assert!((e_v2 - 0.25).abs() < 1e-9);

        // Case 3: midpoint has lowest error (v1 at z=-2, v2 at z=+2 -> midpoint at z=0)
        let (p_mid, e_mid) = calculate_optimal_vertex(&q, [0.0, 0.0, -2.0], [2.0, 0.0, 2.0]);
        assert_eq!(p_mid, [1.0, 0.0, 0.0]);
        assert!(e_mid < 1e-12);
    }

    #[test]
    fn test_simplify_presets_monotonicity_and_watertightness_on_sphere() {
        use crate::repair::diagnostics::MeshHealth;
        use crate::test_helpers::make_uv_sphere;

        let sphere = make_uv_sphere(12, 24, 10.0);
        assert!(MeshHealth::analyze(&sphere).is_watertight);
        let initial_tris = sphere.triangle_count();

        let mut prev_tris = initial_tris;
        for preset in [
            SimplifyPreset::ExtraHigh,
            SimplifyPreset::High,
            SimplifyPreset::Medium,
            SimplifyPreset::Low,
            SimplifyPreset::ExtraLow,
        ] {
            let mut m = sphere.clone();
            let _ = simplify_mesh(&mut m, &SimplifyOptions::with_preset(preset));
            let health = MeshHealth::analyze(&m);
            assert!(
                health.is_watertight,
                "Sphere simplified with {:?} must remain watertight",
                preset
            );
            assert!(
                m.triangle_count() <= prev_tris,
                "Expected monotonic reduction for {:?}: {} > {}",
                preset,
                m.triangle_count(),
                prev_tris
            );
            prev_tris = m.triangle_count();
        }
        assert!(prev_tris < initial_tris);
    }

    #[test]
    fn test_simplify_options_aliases_unwelded_and_guards() {
        use crate::test_helpers::make_uv_sphere;

        assert_eq!(
            "extrahigh".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::ExtraHigh
        );
        assert_eq!(
            "extra_high".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::ExtraHigh
        );
        assert_eq!(
            "med".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::Medium
        );
        assert_eq!(
            "extralow".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::ExtraLow
        );
        assert_eq!(
            "extra_low".parse::<SimplifyPreset>().unwrap(),
            SimplifyPreset::ExtraLow
        );

        // < 4 triangles -> returns 0 immediately
        let mut tiny = Mesh::new();
        let a = tiny.add_vertex(0.0, 0.0, 0.0);
        let b = tiny.add_vertex(1.0, 0.0, 0.0);
        let c = tiny.add_vertex(0.0, 1.0, 0.0);
        tiny.add_triangle(a, b, c);
        assert_eq!(simplify_mesh(&mut tiny, &SimplifyOptions::default()), 0);

        // Unwelded sphere (triplicated vertices like raw STL) triggers auto-weld before QEM
        let welded_sphere = make_uv_sphere(8, 16, 10.0);
        let mut unwelded = Mesh::new();
        for t in &welded_sphere.triangles {
            let v1 = welded_sphere.vertices[t.v1 as usize];
            let v2 = welded_sphere.vertices[t.v2 as usize];
            let v3 = welded_sphere.vertices[t.v3 as usize];
            let i1 = unwelded.add_vertex(v1.x, v1.y, v1.z);
            let i2 = unwelded.add_vertex(v2.x, v2.y, v2.z);
            let i3 = unwelded.add_vertex(v3.x, v3.y, v3.z);
            unwelded.add_triangle(i1, i2, i3);
        }
        assert!(unwelded.vertex_count() > unwelded.triangle_count());
        let removed = simplify_mesh(
            &mut unwelded,
            &SimplifyOptions {
                preset: None,
                max_error: Some(0.5),
                decimate_ratio: None,
            },
        );
        assert!(removed > 0);
        assert!(crate::repair::diagnostics::MeshHealth::analyze(&unwelded).is_watertight);

        // Decimate ratio 0% removes 0 triangles; 100% clamps target >= 4
        let mut s0 = welded_sphere.clone();
        assert_eq!(
            simplify_mesh(&mut s0, &SimplifyOptions::with_decimate_ratio(0.0)),
            0
        );
        let mut s100 = welded_sphere.clone();
        let _ = simplify_mesh(&mut s100, &SimplifyOptions::with_decimate_ratio(100.0));
        assert!(s100.triangle_count() >= 4);
    }
}
