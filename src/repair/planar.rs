use crate::mesh::{Mesh, Triangle};
use crate::repair::welding::compact_vertices;
use std::collections::{HashMap, HashSet, VecDeque};

/// Calculates the normalized unit normal of a triangle.
/// Returns None if the triangle is degenerate (area ~ 0).
fn triangle_normal(mesh: &Mesh, tri: &Triangle) -> Option<[f32; 3]> {
    let p1 = mesh.vertices.get(tri.v1 as usize)?;
    let p2 = mesh.vertices.get(tri.v2 as usize)?;
    let p3 = mesh.vertices.get(tri.v3 as usize)?;

    let e1 = [p2.x - p1.x, p2.y - p1.y, p2.z - p1.z];
    let e2 = [p3.x - p1.x, p3.y - p1.y, p3.z - p1.z];

    let n = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];

    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 1e-10 {
        Some([n[0] / len, n[1] / len, n[2] / len])
    } else {
        None
    }
}

/// Computes the 3D area of a triangle.
fn triangle_area(mesh: &Mesh, tri: &Triangle) -> f64 {
    let Some(p1) = mesh.vertices.get(tri.v1 as usize) else {
        return 0.0;
    };
    let Some(p2) = mesh.vertices.get(tri.v2 as usize) else {
        return 0.0;
    };
    let Some(p3) = mesh.vertices.get(tri.v3 as usize) else {
        return 0.0;
    };

    let e1 = [
        (p2.x - p1.x) as f64,
        (p2.y - p1.y) as f64,
        (p2.z - p1.z) as f64,
    ];
    let e2 = [
        (p3.x - p1.x) as f64,
        (p3.y - p1.y) as f64,
        (p3.z - p1.z) as f64,
    ];

    let cross = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];

    0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt()
}

/// Clusters adjacent triangles whose normals deviate by at most `angle_tolerance_deg`.
pub fn cluster_coplanar_faces(mesh: &Mesh, angle_tolerance_deg: f32) -> Vec<Vec<usize>> {
    let num_triangles = mesh.triangles.len();
    if num_triangles == 0 {
        return Vec::new();
    }

    // Compute normals
    let normals: Vec<Option<[f32; 3]>> = mesh
        .triangles
        .iter()
        .map(|tri| triangle_normal(mesh, tri))
        .collect();

    // Map each undirected edge (min_v, max_v) to incident faces and forward flag
    type Edge = (u32, u32);
    let mut edge_to_faces: HashMap<Edge, Vec<(usize, bool)>> =
        HashMap::with_capacity(num_triangles * 3 / 2);

    for (t_idx, tri) in mesh.triangles.iter().enumerate() {
        let edges = [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)];
        for (u, v) in edges {
            let (min_v, max_v) = if u < v { (u, v) } else { (v, u) };
            let is_forward = u < v;
            edge_to_faces
                .entry((min_v, max_v))
                .or_default()
                .push((t_idx, is_forward));
        }
    }

    // Convert tolerance to cosine threshold
    let rad = (angle_tolerance_deg.max(0.0)).to_radians();
    let cos_threshold = rad.cos().clamp(-1.0, 1.0) - 1e-6;

    let mut visited = vec![false; num_triangles];
    let mut clusters = Vec::new();
    let mut queue = VecDeque::new();

    for start_face in 0..num_triangles {
        if visited[start_face] {
            continue;
        }

        let Some(seed_norm) = normals[start_face] else {
            visited[start_face] = true;
            continue;
        };

        visited[start_face] = true;
        queue.push_back(start_face);

        let mut cluster = Vec::new();

        while let Some(curr_face) = queue.pop_front() {
            cluster.push(curr_face);
            let tri = &mesh.triangles[curr_face];
            let edges = [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)];

            for (u, v) in edges {
                let (min_v, max_v) = if u < v { (u, v) } else { (v, u) };
                if let Some(faces) = edge_to_faces.get(&(min_v, max_v)) {
                    // Only traverse 2-manifold edges
                    if faces.len() == 2 {
                        let (f0, f0_fwd) = faces[0];
                        let (f1, f1_fwd) = faces[1];
                        let (neighbor_face, neighbor_fwd) = if f0 == curr_face {
                            (f1, f1_fwd)
                        } else {
                            (f0, f0_fwd)
                        };

                        let curr_fwd = if f0 == curr_face { f0_fwd } else { f1_fwd };

                        // Check manifold winding consistency along shared edge
                        if curr_fwd != neighbor_fwd && !visited[neighbor_face] {
                            if let Some(neigh_norm) = normals[neighbor_face] {
                                let dot = seed_norm[0] * neigh_norm[0]
                                    + seed_norm[1] * neigh_norm[1]
                                    + seed_norm[2] * neigh_norm[2];
                                if dot >= cos_threshold {
                                    visited[neighbor_face] = true;
                                    queue.push_back(neighbor_face);
                                }
                            }
                        }
                    }
                }
            }
        }

        clusters.push(cluster);
    }

    clusters
}

/// 2D cross product of vectors (p2 - p1) and (p3 - p2).
fn cross_2d(p1: [f64; 2], p2: [f64; 2], p3: [f64; 2]) -> f64 {
    (p2[0] - p1[0]) * (p3[1] - p2[1]) - (p2[1] - p1[1]) * (p3[0] - p2[0])
}

/// Checks if 2D point `p` is strictly inside or on the boundary of CCW triangle `(a, b, c)`.
fn point_in_triangle_2d(p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> bool {
    let cp1 = cross_2d(a, b, p);
    let cp2 = cross_2d(b, c, p);
    let cp3 = cross_2d(c, a, p);
    cp1 >= -1e-10 && cp2 >= -1e-10 && cp3 >= -1e-10
}

/// Triangulates a simple 2D polygon using ear clipping.
/// Returns a list of vertex index triplets (referencing `poly2d` indices) if successful.
fn ear_clip_polygon_2d(poly2d: &[[f64; 2]]) -> Option<Vec<(usize, usize, usize)>> {
    let n = poly2d.len();
    if n < 3 {
        return None;
    }
    if n == 3 {
        return Some(vec![(0, 1, 2)]);
    }

    // Compute signed area
    let mut area = 0.0f64;
    for i in 0..n {
        let j = (i + 1) % n;
        area += poly2d[i][0] * poly2d[j][1] - poly2d[j][0] * poly2d[i][1];
    }

    if area.abs() < 1e-12 {
        return None;
    }

    let mut active: Vec<usize> = if area > 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };

    let mut triangles = Vec::with_capacity(n - 2);
    let mut iterations = 0;
    let max_iterations = n * n + 20;

    while active.len() > 3 && iterations < max_iterations {
        iterations += 1;
        let k = active.len();
        let mut ear_found = false;

        for i in 0..k {
            let prev = active[(i + k - 1) % k];
            let curr = active[i];
            let next = active[(i + 1) % k];

            // Check if strictly convex
            if cross_2d(poly2d[prev], poly2d[curr], poly2d[next]) <= 1e-10 {
                continue;
            }

            // Check if any other point lies inside this candidate ear
            let mut point_inside = false;
            for &other in &active {
                if other != prev && other != curr && other != next {
                    if point_in_triangle_2d(poly2d[other], poly2d[prev], poly2d[curr], poly2d[next])
                    {
                        point_inside = true;
                        break;
                    }
                }
            }

            if !point_inside {
                triangles.push((prev, curr, next));
                active.remove(i);
                ear_found = true;
                break;
            }
        }

        if !ear_found {
            // Cannot find a valid ear, abort retriangulation to avoid degenerate triangles
            return None;
        }
    }

    if active.len() == 3 {
        triangles.push((active[0], active[1], active[2]));
    }

    if triangles.len() == n - 2 {
        Some(triangles)
    } else {
        None
    }
}

/// Simplifies coplanar facets across `mesh` by replacing internal tessellation
/// with minimal 2D triangulation while freezing boundary edges and feature vertices.
/// Returns the number of triangles eliminated.
pub fn simplify_planar_mesh(mesh: &mut Mesh, angle_tolerance_deg: f32) -> usize {
    if mesh.triangles.len() < 3 {
        return 0;
    }

    let clusters = cluster_coplanar_faces(mesh, angle_tolerance_deg);
    let mut faces_to_remove = HashSet::new();
    let mut replacement_triangles = Vec::new();

    for cluster in clusters {
        // Can only reduce if cluster has more than 1 triangle
        if cluster.len() <= 1 {
            continue;
        }

        // 1. Identify directed boundary edges of cluster
        // An edge is boundary if its reverse directed edge is NOT in the cluster
        let mut cluster_edges: HashSet<(u32, u32)> = HashSet::with_capacity(cluster.len() * 3);
        for &f_idx in &cluster {
            let tri = &mesh.triangles[f_idx];
            cluster_edges.insert((tri.v1, tri.v2));
            cluster_edges.insert((tri.v2, tri.v3));
            cluster_edges.insert((tri.v3, tri.v1));
        }

        let mut boundary_edges: Vec<(u32, u32)> = Vec::new();
        for &(u, v) in &cluster_edges {
            if !cluster_edges.contains(&(v, u)) {
                boundary_edges.push((u, v));
            }
        }

        if boundary_edges.len() < 3 {
            continue;
        }

        // 2. Identify boundary vertices and internal vertices
        let mut boundary_vertices: HashSet<u32> = HashSet::new();
        let mut outgoing: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut incoming_count: HashMap<u32, usize> = HashMap::new();

        for &(u, v) in &boundary_edges {
            boundary_vertices.insert(u);
            boundary_vertices.insert(v);
            outgoing.entry(u).or_default().push(v);
            *incoming_count.entry(v).or_default() += 1;
        }

        // Collect all vertices in the cluster
        let mut all_cluster_vertices: HashSet<u32> = HashSet::new();
        for &f_idx in &cluster {
            let tri = &mesh.triangles[f_idx];
            all_cluster_vertices.insert(tri.v1);
            all_cluster_vertices.insert(tri.v2);
            all_cluster_vertices.insert(tri.v3);
        }

        let internal_vertex_count = all_cluster_vertices
            .iter()
            .filter(|v| !boundary_vertices.contains(v))
            .count();

        // If there are no internal vertices, the cluster cannot be simplified without moving boundary vertices
        if internal_vertex_count == 0 {
            continue;
        }

        // 3. Verify that boundary forms a single simple closed cycle
        // Every boundary vertex must have in-degree 1 and out-degree 1
        if outgoing.len() != boundary_edges.len()
            || !outgoing.values().all(|targets| targets.len() == 1)
            || !incoming_count.values().all(|&c| c == 1)
        {
            continue;
        }

        // Trace the single boundary loop
        let start_v = boundary_edges[0].0;
        let mut loop_verts = Vec::with_capacity(boundary_edges.len());
        let mut curr = start_v;

        loop {
            loop_verts.push(curr);
            let next = outgoing[&curr][0];
            if next == start_v {
                break;
            }
            if loop_verts.len() > boundary_edges.len() {
                // Loop length exceeded without closing
                break;
            }
            curr = next;
        }

        if loop_verts.len() != boundary_edges.len() {
            // Not a single simple cycle (multiple disconnected cycles or hole)
            continue;
        }

        let n = loop_verts.len();
        if n < 3 || n - 2 >= cluster.len() {
            continue;
        }

        // 4. Compute cluster seed normal and basis for 2D projection
        let Some(seed_norm) = triangle_normal(mesh, &mesh.triangles[cluster[0]]) else {
            continue;
        };

        // Orthonormal basis (U, V) such that U x V = seed_norm
        let a = if seed_norm[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };

        let ux = a[1] * seed_norm[2] - a[2] * seed_norm[1];
        let uy = a[2] * seed_norm[0] - a[0] * seed_norm[2];
        let uz = a[0] * seed_norm[1] - a[1] * seed_norm[0];
        let u_len = (ux * ux + uy * uy + uz * uz).sqrt();
        if u_len < 1e-12 {
            continue;
        }
        let u_basis = [ux / u_len, uy / u_len, uz / u_len];

        let vx = seed_norm[1] * u_basis[2] - seed_norm[2] * u_basis[1];
        let vy = seed_norm[2] * u_basis[0] - seed_norm[0] * u_basis[2];
        let vz = seed_norm[0] * u_basis[1] - seed_norm[1] * u_basis[0];
        let v_basis = [vx, vy, vz];

        // Project loop vertices to 2D
        let mut poly2d = Vec::with_capacity(n);
        let mut valid_projection = true;
        for &v_idx in &loop_verts {
            if let Some(pt) = mesh.vertices.get(v_idx as usize) {
                let px = (pt.x * u_basis[0] + pt.y * u_basis[1] + pt.z * u_basis[2]) as f64;
                let py = (pt.x * v_basis[0] + pt.y * v_basis[1] + pt.z * v_basis[2]) as f64;
                poly2d.push([px, py]);
            } else {
                valid_projection = false;
                break;
            }
        }

        if !valid_projection {
            continue;
        }

        // 5. Ear clipping retriangulation in 2D
        let Some(clipped_indices) = ear_clip_polygon_2d(&poly2d) else {
            continue;
        };

        let candidate_triangles: Vec<Triangle> = clipped_indices
            .into_iter()
            .map(|(i1, i2, i3)| Triangle::new(loop_verts[i1], loop_verts[i2], loop_verts[i3]))
            .collect();

        // 6. Verification: Check that new triangles have matching normals and preserve total area
        let original_area: f64 = cluster
            .iter()
            .map(|&f| triangle_area(mesh, &mesh.triangles[f]))
            .sum();
        let new_area: f64 = candidate_triangles
            .iter()
            .map(|t| triangle_area(mesh, t))
            .sum();

        let area_diff = (new_area - original_area).abs();
        let max_area = original_area.max(new_area);
        if max_area > 0.0 && (area_diff / max_area) > 0.01 {
            // Area discrepancy indicates folding or invalid triangulation
            continue;
        }

        let mut normals_valid = true;
        for tri in &candidate_triangles {
            if let Some(norm) = triangle_normal(mesh, tri) {
                let dot = norm[0] * seed_norm[0] + norm[1] * seed_norm[1] + norm[2] * seed_norm[2];
                if dot <= 0.5 {
                    normals_valid = false;
                    break;
                }
            } else {
                normals_valid = false;
                break;
            }
        }

        if !normals_valid {
            continue;
        }

        // Replacement approved!
        for &f_idx in &cluster {
            faces_to_remove.insert(f_idx);
        }
        replacement_triangles.extend(candidate_triangles);
    }

    if faces_to_remove.is_empty() {
        return 0;
    }

    let initial_count = mesh.triangles.len();
    let mut kept_triangles =
        Vec::with_capacity(initial_count - faces_to_remove.len() + replacement_triangles.len());

    for (idx, tri) in mesh.triangles.iter().enumerate() {
        if !faces_to_remove.contains(&idx) {
            kept_triangles.push(*tri);
        }
    }

    kept_triangles.extend(replacement_triangles);
    let final_count = kept_triangles.len();
    mesh.triangles = kept_triangles;

    // Prune the unreferenced internal vertices
    compact_vertices(mesh);

    if initial_count > final_count {
        initial_count - final_count
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_coplanar_clustering_flat_and_angled() {
        let mut mesh = Mesh::new();
        // Create 2 flat coplanar triangles forming a quad on Z=0
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);

        // Triangles sharing edge (v0, v2)
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v2, v3);

        // Third triangle angled at 45 degrees sharing edge (v1, v2)
        let v4 = mesh.add_vertex(2.0, 0.0, 1.0);
        mesh.add_triangle(v1, v4, v2);

        // With angle_tolerance 0.5 degrees:
        let clusters = cluster_coplanar_faces(&mesh, 0.5);
        // Should have 2 clusters: {0, 1} and {2}
        assert_eq!(clusters.len(), 2);
        let c0 = &clusters[0];
        let c1 = &clusters[1];

        let (flat_c, angled_c) = if c0.len() == 2 { (c0, c1) } else { (c1, c0) };
        assert_eq!(flat_c.len(), 2);
        assert_eq!(angled_c.len(), 1);
        assert!(flat_c.contains(&0) && flat_c.contains(&1));
        assert!(angled_c.contains(&2));
    }

    #[test]
    fn test_normal_angular_threshold_boundary() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
        let _v3 = mesh.add_vertex(0.0, 10.0, 0.0);

        mesh.add_triangle(v0, v1, v2);

        // Create triangle with slight incline of ~0.3 degrees
        // tan(0.3 deg) ~ 0.005236 -> z = 0.05236 at x=10
        let z_offset = 10.0 * (0.3f32.to_radians()).tan();
        let v3_slight = mesh.add_vertex(0.0, 10.0, z_offset);
        mesh.add_triangle(v0, v2, v3_slight);

        // Tolerance of 0.5 deg should cluster them together
        let clusters_merged = cluster_coplanar_faces(&mesh, 0.5);
        assert_eq!(clusters_merged.len(), 1);
        assert_eq!(clusters_merged[0].len(), 2);

        // Tolerance of 0.1 deg should separate them
        let clusters_split = cluster_coplanar_faces(&mesh, 0.1);
        assert_eq!(clusters_split.len(), 2);
    }

    #[test]
    fn test_planar_simplification_subdivided_plane() {
        let mut mesh = Mesh::new();
        // 4x4 grid of squares = 16 squares = 32 triangles
        // Vertices at (x, y, 0)
        let n = 4;
        let mut vert_grid = vec![vec![0u32; n + 1]; n + 1];
        for y in 0..=n {
            for x in 0..=n {
                vert_grid[y][x] = mesh.add_vertex(x as f32, y as f32, 0.0);
            }
        }

        for y in 0..n {
            for x in 0..n {
                let v00 = vert_grid[y][x];
                let v10 = vert_grid[y][x + 1];
                let v11 = vert_grid[y + 1][x + 1];
                let v01 = vert_grid[y + 1][x];

                mesh.add_triangle(v00, v10, v11);
                mesh.add_triangle(v00, v11, v01);
            }
        }

        assert_eq!(mesh.triangle_count(), 32);
        assert_eq!(mesh.vertex_count(), 25); // 5x5 vertices = 25

        let removed = simplify_planar_mesh(&mut mesh, 0.5);
        // Perimeter has 4 * 4 = 16 vertices.
        // Retriangulated polygon will have 16 - 2 = 14 triangles.
        // 32 - 14 = 18 triangles removed.
        assert_eq!(removed, 18);
        assert_eq!(mesh.triangle_count(), 14);
        // Internal vertices (3x3 = 9) removed, leaving 16 boundary vertices
        assert_eq!(mesh.vertex_count(), 16);

        // Verify boundary coordinates are strictly preserved
        for v in &mesh.vertices {
            assert!(v.x == 0.0 || v.x == 4.0 || v.y == 0.0 || v.y == 4.0);
            assert_eq!(v.z, 0.0);
        }
    }

    #[test]
    fn test_planar_simplification_preserves_sharp_cube_boundaries() {
        // A cube with 6 faces where each face is a subdivided 2x2 grid (8 triangles per face = 48 triangles)
        let mut mesh = Mesh::new();
        // Create top face (Z=1) subdivided 2x2 (8 triangles)
        let mut top_grid = vec![vec![0u32; 3]; 3];
        for y in 0..=2 {
            for x in 0..=2 {
                top_grid[y][x] = mesh.add_vertex(x as f32, y as f32, 2.0);
            }
        }
        for y in 0..2 {
            for x in 0..2 {
                mesh.add_triangle(top_grid[y][x], top_grid[y][x + 1], top_grid[y + 1][x + 1]);
                mesh.add_triangle(top_grid[y][x], top_grid[y + 1][x + 1], top_grid[y + 1][x]);
            }
        }

        // Add 1 side triangle angled at 90 degrees sharing an edge with top face
        let v_down = mesh.add_vertex(0.0, 0.0, 0.0);
        mesh.add_triangle(top_grid[0][0], v_down, top_grid[0][1]);

        let initial_tri_count = mesh.triangle_count();
        assert_eq!(initial_tri_count, 9);

        let removed = simplify_planar_mesh(&mut mesh, 0.5);
        // Top face had 8 triangles with perimeter of 8 vertices -> retriangulated into 8 - 2 = 6 triangles.
        // 8 - 6 = 2 triangles removed. The side triangle remains untouched!
        assert_eq!(removed, 2);
        assert_eq!(mesh.triangle_count(), 7);

        // Center vertex (1.0, 1.0, 2.0) was removed
        assert!(!mesh.vertices.iter().any(|v| (v.x - 1.0).abs() < 1e-4
            && (v.y - 1.0).abs() < 1e-4
            && (v.z - 2.0).abs() < 1e-4));
    }

    #[test]
    fn test_planar_simplification_concave_l_shape() {
        let mut mesh = Mesh::new();
        // 3 squares forming an L: (0,0)-(1,1), (1,0)-(2,1), (0,1)-(1,2)
        // Subdivided into 2x2 each, so 3 * 4 = 12 quads = 24 triangles
        let mut vert_map = HashMap::new();
        for y in 0..=4 {
            for x in 0..=4 {
                // L-shape: valid if (x <= 2 and y <= 4) or (x <= 4 and y <= 2)
                if (x <= 2 && y <= 4) || (x <= 4 && y <= 2) {
                    let idx = mesh.add_vertex(x as f32, y as f32, 0.0);
                    vert_map.insert((x, y), idx);
                }
            }
        }

        for y in 0..4 {
            for x in 0..4 {
                if let (Some(&v00), Some(&v10), Some(&v11), Some(&v01)) = (
                    vert_map.get(&(x, y)),
                    vert_map.get(&(x + 1, y)),
                    vert_map.get(&(x + 1, y + 1)),
                    vert_map.get(&(x, y + 1)),
                ) {
                    mesh.add_triangle(v00, v10, v11);
                    mesh.add_triangle(v00, v11, v01);
                }
            }
        }

        assert_eq!(mesh.triangle_count(), 24);
        let removed = simplify_planar_mesh(&mut mesh, 0.5);
        assert!(removed > 0);
        // All resulting triangles must be in the plane Z=0 and valid
        for tri in &mesh.triangles {
            assert!(triangle_normal(&mesh, tri).is_some());
        }
    }

    #[test]
    fn test_planar_simplification_edge_cases_holes_and_guards() {
        // < 3 triangles returns 0
        let mut two_tris = Mesh::new();
        let a0 = two_tris.add_vertex(0.0, 0.0, 0.0);
        let a1 = two_tris.add_vertex(1.0, 0.0, 0.0);
        let a2 = two_tris.add_vertex(1.0, 1.0, 0.0);
        let a3 = two_tris.add_vertex(0.0, 1.0, 0.0);
        two_tris.add_triangle(a0, a1, a2);
        two_tris.add_triangle(a0, a2, a3);
        assert_eq!(simplify_planar_mesh(&mut two_tris, 0.5), 0);

        // Coplanar ring around a center hole (3x3 grid missing the center quad -> 2 boundary loops)
        let mut holed = Mesh::new();
        let mut grid = vec![vec![0u32; 4]; 4];
        for (y, row) in grid.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                *cell = holed.add_vertex(x as f32, y as f32, 0.0);
            }
        }
        for y in 0..3 {
            for x in 0..3 {
                if x == 1 && y == 1 {
                    continue; // hole in center
                }
                holed.add_triangle(grid[y][x], grid[y][x + 1], grid[y + 1][x + 1]);
                holed.add_triangle(grid[y][x], grid[y + 1][x + 1], grid[y + 1][x]);
            }
        }
        // Plus an internal vertex by subdividing one outer quad? Even without, 2 boundary loops must be skipped safely
        assert_eq!(holed.triangle_count(), 16);
        assert_eq!(simplify_planar_mesh(&mut holed, 0.5), 0);
        assert_eq!(holed.triangle_count(), 16);

        // Mesh with degenerate triangle and conflicting winding
        let mut mixed = Mesh::new();
        let p0 = mixed.add_vertex(0.0, 0.0, 0.0);
        let p1 = mixed.add_vertex(1.0, 0.0, 0.0);
        let p2 = mixed.add_vertex(1.0, 1.0, 0.0);
        let p3 = mixed.add_vertex(0.0, 1.0, 0.0);
        mixed.add_triangle(p0, p1, p2);
        mixed.add_triangle(p2, p0, p3); // conflicting winding along shared edge (p0, p2)
        mixed.add_triangle(p0, p0, p1); // degenerate triangle
        assert_eq!(simplify_planar_mesh(&mut mixed, -1.0), 0);
        assert_eq!(cluster_coplanar_faces(&mixed, 0.0).len(), 2);
    }
}
