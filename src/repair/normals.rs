use std::collections::{HashMap, VecDeque};

use rayon::prelude::*;

use crate::mesh::Mesh;

/// Reorients triangles in `mesh` so that adjacent triangles sharing an edge have consistent winding orders.
/// Returns the number of triangles whose winding order was flipped.
pub fn unify_normals(mesh: &mut Mesh) -> usize {
    if mesh.triangles.len() <= 1 {
        return 0;
    }

    let num_triangles = mesh.triangles.len();
    let mut flipped_count = 0;

    // Edge adjacency: (min(u, v), max(u, v)) -> Vec<(triangle_idx, is_forward)>
    // is_forward = true if triangle has edge (u, v) with u < v; false if v > u (i.e. v -> u)
    type Edge = (u32, u32);
    let mut edge_to_faces: HashMap<Edge, Vec<(usize, bool)>> = HashMap::new();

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

    // Build face adjacency graph for manifold edges (exactly 2 faces)
    // face_adj[face_a] = Vec<(face_b, edge, face_a_is_forward)>
    let mut face_adj: Vec<Vec<(usize, Edge, bool)>> = vec![Vec::new(); num_triangles];

    for (&edge, faces) in &edge_to_faces {
        if faces.len() == 2 {
            let (f0, f0_fwd) = faces[0];
            let (f1, f1_fwd) = faces[1];
            face_adj[f0].push((f1, edge, f0_fwd));
            face_adj[f1].push((f0, edge, f1_fwd));
        }
    }

    let mut visited = vec![false; num_triangles];
    let mut queue = VecDeque::new();

    for start_face in 0..num_triangles {
        if visited[start_face] {
            continue;
        }

        visited[start_face] = true;
        queue.push_back(start_face);

        let mut component_faces = Vec::new();

        while let Some(curr) = queue.pop_front() {
            component_faces.push(curr);

            let curr_edges = {
                let tri = &mesh.triangles[curr];
                [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)]
            };

            for &(nbr, edge, _) in &face_adj[curr] {
                if visited[nbr] {
                    continue;
                }

                // Check how curr traverses `edge`
                let curr_direction = curr_edges.iter().find_map(|&(u, v)| {
                    let canon = if u < v { (u, v) } else { (v, u) };
                    if canon == edge { Some((u, v)) } else { None }
                });

                // Check how nbr traverses `edge`
                let nbr_edges = {
                    let tri = &mesh.triangles[nbr];
                    [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)]
                };

                let nbr_direction = nbr_edges.iter().find_map(|&(u, v)| {
                    let canon = if u < v { (u, v) } else { (v, u) };
                    if canon == edge { Some((u, v)) } else { None }
                });

                if let (Some(curr_dir), Some(nbr_dir)) = (curr_direction, nbr_direction) {
                    // For consistent orientation, one must be u -> v and other must be v -> u
                    if curr_dir == nbr_dir {
                        // Inconsistent! Flip nbr by swapping v2 and v3
                        let tri = &mut mesh.triangles[nbr];
                        std::mem::swap(&mut tri.v2, &mut tri.v3);
                        flipped_count += 1;
                    }
                }

                visited[nbr] = true;
                queue.push_back(nbr);
            }
        }

        // Global outward orientation check for this component
        let mut is_closed = true;
        for &t_idx in &component_faces {
            let tri = &mesh.triangles[t_idx];
            let edges = [
                (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
                (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
                (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
            ];
            for e in edges {
                if edge_to_faces.get(&e).map(|f| f.len()).unwrap_or(0) == 1 {
                    is_closed = false;
                    break;
                }
            }
            if !is_closed {
                break;
            }
        }

        let should_flip = if is_closed {
            let vol = calculate_signed_volume(mesh, &component_faces);
            vol < -1e-6
        } else {
            should_flip_open_component(mesh, &component_faces)
        };

        if should_flip {
            for &t_idx in &component_faces {
                let tri = &mut mesh.triangles[t_idx];
                std::mem::swap(&mut tri.v2, &mut tri.v3);
                flipped_count += 1;
            }
        }
    }

    flipped_count
}

fn calculate_signed_volume(mesh: &Mesh, component: &[usize]) -> f64 {
    let vol: f64 = component
        .par_iter()
        .map(|&t_idx| {
            let tri = &mesh.triangles[t_idx];
            let v1 = mesh.vertices[tri.v1 as usize];
            let v2 = mesh.vertices[tri.v2 as usize];
            let v3 = mesh.vertices[tri.v3 as usize];
            let cross_x = (v2.y as f64) * (v3.z as f64) - (v2.z as f64) * (v3.y as f64);
            let cross_y = (v2.z as f64) * (v3.x as f64) - (v2.x as f64) * (v3.z as f64);
            let cross_z = (v2.x as f64) * (v3.y as f64) - (v2.y as f64) * (v3.x as f64);
            (v1.x as f64) * cross_x + (v1.y as f64) * cross_y + (v1.z as f64) * cross_z
        })
        .sum();
    vol / 6.0
}

fn should_flip_open_component(mesh: &Mesh, component: &[usize]) -> bool {
    if component.is_empty() {
        return false;
    }

    // Compute centroid of component vertices in parallel
    let (sum_x, sum_y, sum_z, vert_count) = component
        .par_iter()
        .map(|&t_idx| {
            let tri = &mesh.triangles[t_idx];
            let mut sx = 0.0f64;
            let mut sy = 0.0f64;
            let mut sz = 0.0f64;
            for &v_idx in &[tri.v1, tri.v2, tri.v3] {
                let v = mesh.vertices[v_idx as usize];
                sx += v.x as f64;
                sy += v.y as f64;
                sz += v.z as f64;
            }
            (sx, sy, sz, 3usize)
        })
        .reduce(
            || (0.0, 0.0, 0.0, 0),
            |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3),
        );

    if vert_count == 0 {
        return false;
    }

    let cx = sum_x / vert_count as f64;
    let cy = sum_y / vert_count as f64;
    let cz = sum_z / vert_count as f64;

    // Find the vertex furthest from the centroid in parallel
    let opt_furthest = component
        .par_iter()
        .flat_map_iter(|&t_idx| {
            let tri = &mesh.triangles[t_idx];
            [tri.v1, tri.v2, tri.v3]
        })
        .map(|v_idx| {
            let v = mesh.vertices[v_idx as usize];
            let dx = (v.x as f64) - cx;
            let dy = (v.y as f64) - cy;
            let dz = (v.z as f64) - cz;
            let dist_sq = dx * dx + dy * dy + dz * dz;
            (dist_sq, v_idx, [dx, dy, dz])
        })
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

    let (furthest_vert, furthest_vec) = match opt_furthest {
        Some((_, v_idx, vec)) => (v_idx, vec),
        None => return false,
    };

    // Outward normal test on triangles incident to furthest_vert in parallel
    let (best_dot, _max_abs_dot) = component
        .par_iter()
        .filter_map(|&t_idx| {
            let tri = &mesh.triangles[t_idx];
            if tri.v1 == furthest_vert || tri.v2 == furthest_vert || tri.v3 == furthest_vert {
                let v1 = mesh.vertices[tri.v1 as usize];
                let v2 = mesh.vertices[tri.v2 as usize];
                let v3 = mesh.vertices[tri.v3 as usize];
                let e1 = [
                    (v2.x - v1.x) as f64,
                    (v2.y - v1.y) as f64,
                    (v2.z - v1.z) as f64,
                ];
                let e2 = [
                    (v3.x - v1.x) as f64,
                    (v3.y - v1.y) as f64,
                    (v3.z - v1.z) as f64,
                ];
                let n = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                let dot = n[0] * furthest_vec[0] + n[1] * furthest_vec[1] + n[2] * furthest_vec[2];
                Some((dot, dot.abs()))
            } else {
                None
            }
        })
        .reduce(
            || (0.0, 0.0),
            |best, item| {
                if item.1 > best.1 { item } else { best }
            },
        );

    best_dot < -1e-5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unify_adjacent_triangles() {
        let mut mesh = Mesh::new();
        // Quad divided into 2 triangles:
        // v0=(0,0,0), v1=(1,0,0), v2=(1,1,0), v3=(0,1,0)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);

        // Triangle 1: CCW (v0, v1, v2) -> shared edge (v2, v0) or (v0, v2)
        mesh.add_triangle(v0, v1, v2);

        // Triangle 2: Inverted winding! (v0, v2, v3) instead of (v0, v3, v2) or (v2, v3, v0)
        // Edge between T1 and T2 is (v0, v2).
        // In T1: v2 -> v0.
        // In T2: v0 -> v2. Wait! In T1: (v0, v1), (v1, v2), (v2, v0). So direction is v2 -> v0.
        // If T2 is (v2, v0, v3), direction in T2 is v2 -> v0 (same direction = conflicting!).
        mesh.add_triangle(v2, v0, v3);

        let flipped = unify_normals(&mut mesh);
        assert_eq!(flipped, 1);

        // After flip, edge should be traversed in opposite directions
        let t1 = &mesh.triangles[0];
        let t2 = &mesh.triangles[1];

        let t1_has_2_to_0 = [(t1.v1, t1.v2), (t1.v2, t1.v3), (t1.v3, t1.v1)].contains(&(v2, v0));
        let t2_has_0_to_2 = [(t2.v1, t2.v2), (t2.v2, t2.v3), (t2.v3, t2.v1)].contains(&(v0, v2));

        assert!(t1_has_2_to_0);
        assert!(t2_has_0_to_2);
    }

    #[test]
    fn test_inverted_closed_cube_flipped_outward() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 1.0);
        let v5 = mesh.add_vertex(1.0, 0.0, 1.0);
        let v6 = mesh.add_vertex(1.0, 1.0, 1.0);
        let v7 = mesh.add_vertex(0.0, 1.0, 1.0);

        // Add 12 triangles of cube with deliberate INWARD orientation (negative volume)
        mesh.add_triangle(v0, v1, v2); // inverted bottom
        mesh.add_triangle(v0, v2, v3);
        mesh.add_triangle(v4, v6, v5); // inverted top
        mesh.add_triangle(v4, v7, v6);
        mesh.add_triangle(v0, v5, v1); // inverted front
        mesh.add_triangle(v0, v4, v5);
        mesh.add_triangle(v3, v2, v6); // inverted back
        mesh.add_triangle(v3, v6, v7);
        mesh.add_triangle(v0, v7, v4); // inverted left
        mesh.add_triangle(v0, v3, v7);
        mesh.add_triangle(v1, v6, v2); // inverted right
        mesh.add_triangle(v1, v5, v6);

        let initial_vol = calculate_signed_volume(&mesh, &(0..12).collect::<Vec<_>>());
        assert!(
            initial_vol < -0.9,
            "Initial volume must be negative: {}",
            initial_vol
        );

        let flipped = unify_normals(&mut mesh);
        assert_eq!(flipped, 12);

        let final_vol = calculate_signed_volume(&mesh, &(0..12).collect::<Vec<_>>());
        assert!(
            final_vol > 0.9,
            "Final volume must be positive (outward): {}",
            final_vol
        );
    }

    #[test]
    fn test_inverted_open_box_flipped_outward() {
        let mut mesh = Mesh::new();
        // Unit box missing top face (z=1)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 1.0);
        let v5 = mesh.add_vertex(1.0, 0.0, 1.0);
        let v6 = mesh.add_vertex(1.0, 1.0, 1.0);
        let v7 = mesh.add_vertex(0.0, 1.0, 1.0);

        // Inverted bottom and 4 sides
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v2, v3);
        mesh.add_triangle(v0, v5, v1);
        mesh.add_triangle(v0, v4, v5);
        mesh.add_triangle(v3, v2, v6);
        mesh.add_triangle(v3, v6, v7);
        mesh.add_triangle(v0, v7, v4);
        mesh.add_triangle(v0, v3, v7);
        mesh.add_triangle(v1, v6, v2);
        mesh.add_triangle(v1, v5, v6);

        let flipped = unify_normals(&mut mesh);
        assert!(flipped > 0, "Should flip inverted open box outward");
    }

    #[test]
    fn test_unify_normals_edge_cases_and_multi_components() {
        use crate::test_helpers::{make_cube, make_inverted_cube, make_open_cube};

        // 0 triangles and 1 triangle
        let mut empty = Mesh::new();
        assert_eq!(unify_normals(&mut empty), 0);

        let mut single = Mesh::new();
        let a = single.add_vertex(0.0, 0.0, 0.0);
        let b = single.add_vertex(1.0, 0.0, 0.0);
        let c = single.add_vertex(0.0, 1.0, 0.0);
        single.add_triangle(a, b, c);
        assert_eq!(unify_normals(&mut single), 0);

        // Two disconnected cubes: one already outward, one inward
        let mut multi = make_cube([0.0, 0.0, 0.0], 1.0);
        let inv = make_inverted_cube([10.0, 0.0, 0.0], 1.0);
        let offset = multi.vertex_count() as u32;
        multi.vertices.extend(inv.vertices);
        for t in inv.triangles {
            multi.add_triangle(t.v1 + offset, t.v2 + offset, t.v3 + offset);
        }

        let flipped = unify_normals(&mut multi);
        assert_eq!(flipped, 12);
        assert!(calculate_signed_volume(&multi, &(0..12).collect::<Vec<_>>()) > 0.9);
        assert!(calculate_signed_volume(&multi, &(12..24).collect::<Vec<_>>()) > 0.9);

        // Open box already outward -> 0 flips
        let mut open_out = make_open_cube([0.0, 0.0, 0.0], 2.0);
        assert_eq!(unify_normals(&mut open_out), 0);

        // Non-manifold degree-3 edge should not hang or panic
        let mut nm = Mesh::new();
        let v0 = nm.add_vertex(0.0, 0.0, 0.0);
        let v1 = nm.add_vertex(1.0, 0.0, 0.0);
        let v2 = nm.add_vertex(0.0, 1.0, 0.0);
        let v3 = nm.add_vertex(0.0, -1.0, 0.0);
        let v4 = nm.add_vertex(0.0, 0.0, 1.0);
        nm.add_triangle(v0, v1, v2);
        nm.add_triangle(v0, v1, v3);
        nm.add_triangle(v0, v1, v4);
        let _ = unify_normals(&mut nm);
    }
}
