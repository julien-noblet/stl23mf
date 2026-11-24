use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use rayon::prelude::*;

use crate::mesh::Mesh;

/// Welds vertices within distance `epsilon` and remaps all face indices.
/// Returns the number of redundant vertices welded.
pub fn weld_vertices(mesh: &mut Mesh, epsilon: f32) -> usize {
    if mesh.vertices.is_empty() || mesh.triangles.is_empty() {
        return 0;
    }

    let eps = if epsilon <= 0.0 { 1e-5 } else { epsilon };
    let eps_sq = eps * eps;
    let inv_eps = 1.0 / eps;

    // Grid coordinates: (kx, ky, kz) -> Vec<canonical_vertex_index>
    let mut grid: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::new();
    let mut vertex_remap: Vec<u32> = Vec::with_capacity(mesh.vertices.len());
    let mut welded_count = 0;

    for (i, v) in mesh.vertices.iter().enumerate() {
        let i = i as u32;
        let kx = (v.x * inv_eps).floor() as i64;
        let ky = (v.y * inv_eps).floor() as i64;
        let kz = (v.z * inv_eps).floor() as i64;

        let mut matched_canonical = None;

        'search: for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let cell = (kx + dx, ky + dy, kz + dz);
                    if let Some(candidates) = grid.get(&cell) {
                        for &cand_idx in candidates {
                            let cand = &mesh.vertices[cand_idx as usize];
                            let d2 = (cand.x - v.x).powi(2)
                                + (cand.y - v.y).powi(2)
                                + (cand.z - v.z).powi(2);
                            if d2 <= eps_sq {
                                matched_canonical = Some(cand_idx);
                                break 'search;
                            }
                        }
                    }
                }
            }
        }

        if let Some(canonical) = matched_canonical {
            vertex_remap.push(canonical);
            welded_count += 1;
        } else {
            vertex_remap.push(i);
            grid.entry((kx, ky, kz)).or_default().push(i);
        }
    }

    // Remap all triangles in parallel
    mesh.triangles.par_iter_mut().for_each(|tri| {
        tri.v1 = vertex_remap[tri.v1 as usize];
        tri.v2 = vertex_remap[tri.v2 as usize];
        tri.v3 = vertex_remap[tri.v3 as usize];
    });

    welded_count
}

/// Removes vertices from `mesh.vertices` that are not referenced by any triangle
/// and updates triangle indices accordingly.
/// Returns the number of orphaned vertices removed.
pub fn compact_vertices(mesh: &mut Mesh) -> usize {
    let referenced: Vec<AtomicBool> = (0..mesh.vertices.len())
        .map(|_| AtomicBool::new(false))
        .collect();

    mesh.triangles.par_iter().for_each(|tri| {
        if let Some(r) = referenced.get(tri.v1 as usize) {
            r.store(true, Ordering::Relaxed);
        }
        if let Some(r) = referenced.get(tri.v2 as usize) {
            r.store(true, Ordering::Relaxed);
        }
        if let Some(r) = referenced.get(tri.v3 as usize) {
            r.store(true, Ordering::Relaxed);
        }
    });

    let mut new_vertices = Vec::new();
    let mut index_map: Vec<Option<u32>> = vec![None; mesh.vertices.len()];

    for (old_idx, is_ref) in referenced.iter().enumerate() {
        if is_ref.load(Ordering::Relaxed) {
            let new_idx = new_vertices.len() as u32;
            new_vertices.push(mesh.vertices[old_idx]);
            index_map[old_idx] = Some(new_idx);
        }
    }

    let removed_count = mesh.vertices.len() - new_vertices.len();
    mesh.vertices = new_vertices;

    mesh.triangles.par_iter_mut().for_each(|tri| {
        tri.v1 = index_map[tri.v1 as usize].unwrap_or(0);
        tri.v2 = index_map[tri.v2 as usize].unwrap_or(0);
        tri.v3 = index_map[tri.v3 as usize].unwrap_or(0);
    });

    removed_count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Triangle;

    #[test]
    fn test_weld_coincident_vertices() {
        let mut mesh = Mesh::new();
        // Triangle 1: (0,0,0), (1,0,0), (0,1,0)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v1, v2);

        // Triangle 2 with duplicate vertices of (1,0,0) and (0,1,0)
        let v3 = mesh.add_vertex(1.0, 0.0, 0.0); // Duplicate of v1
        let v4 = mesh.add_vertex(0.0, 1.0, 0.0); // Duplicate of v2
        let v5 = mesh.add_vertex(1.0, 1.0, 0.0); // New vertex
        mesh.add_triangle(v3, v4, v5);

        assert_eq!(mesh.vertex_count(), 6);

        let welded = weld_vertices(&mut mesh, 1e-4);
        assert_eq!(welded, 2);

        // Triangles should now share v1 and v2
        assert_eq!(mesh.triangles[1], Triangle::new(v1, v2, v5));
    }

    #[test]
    fn test_compact_vertices() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let _unused1 = mesh.add_vertex(5.0, 5.0, 5.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let _unused2 = mesh.add_vertex(9.0, 9.0, 9.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v1, v2);

        assert_eq!(mesh.vertex_count(), 5);
        let removed = compact_vertices(&mut mesh);
        assert_eq!(removed, 2);
        assert_eq!(mesh.vertex_count(), 3);
        assert_eq!(mesh.triangles[0], Triangle::new(0, 1, 2));
    }

    #[test]
    fn test_weld_empty_and_non_positive_epsilon() {
        let mut empty = Mesh::new();
        assert_eq!(weld_vertices(&mut empty, 1e-4), 0);
        assert_eq!(compact_vertices(&mut empty), 0);

        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 0.0, 1e-6); // within 1e-5 fallback
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v3, v1, v2);

        // epsilon <= 0 falls back to 1e-5
        assert_eq!(weld_vertices(&mut mesh, 0.0), 1);
        assert_eq!(compact_vertices(&mut mesh), 1);
        // Second compact finds 0 unreferenced vertices
        assert_eq!(compact_vertices(&mut mesh), 0);
    }

    #[test]
    fn test_weld_across_grid_cell_boundary_and_outside_tolerance() {
        let mut mesh = Mesh::new();
        // Grid cell size = 1e-4 -> boundary at 1.0000
        let v0 = mesh.add_vertex(0.99996, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.00004, 0.0, 0.0); // distance = 8e-5 <= 1e-4, in adjacent cell!
        let v2 = mesh.add_vertex(1.00020, 0.0, 0.0); // distance > 1e-4 from both
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v2, v3);
        mesh.add_triangle(v1, v2, v3);

        let welded = weld_vertices(&mut mesh, 1e-4);
        assert_eq!(welded, 1);
        assert_eq!(mesh.triangles[1].v1, v0);
    }
}
