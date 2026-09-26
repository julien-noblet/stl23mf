use std::collections::{HashMap, VecDeque};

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

        while let Some(curr) = queue.pop_front() {
            let curr_edges = {
                let tri = &mesh.triangles[curr];
                [
                    (tri.v1, tri.v2),
                    (tri.v2, tri.v3),
                    (tri.v3, tri.v1),
                ]
            };

            for &(nbr, edge, _) in &face_adj[curr] {
                if visited[nbr] {
                    continue;
                }

                // Check how curr traverses `edge`
                let curr_direction = curr_edges.iter().find_map(|&(u, v)| {
                    let canon = if u < v { (u, v) } else { (v, u) };
                    if canon == edge {
                        Some((u, v))
                    } else {
                        None
                    }
                });

                // Check how nbr traverses `edge`
                let nbr_edges = {
                    let tri = &mesh.triangles[nbr];
                    [
                        (tri.v1, tri.v2),
                        (tri.v2, tri.v3),
                        (tri.v3, tri.v1),
                    ]
                };

                let nbr_direction = nbr_edges.iter().find_map(|&(u, v)| {
                    let canon = if u < v { (u, v) } else { (v, u) };
                    if canon == edge {
                        Some((u, v))
                    } else {
                        None
                    }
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
    }

    flipped_count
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

        let t1_has_2_to_0 = [(t1.v1, t1.v2), (t1.v2, t1.v3), (t1.v3, t1.v1)]
            .contains(&(v2, v0));
        let t2_has_0_to_2 = [(t2.v1, t2.v2), (t2.v2, t2.v3), (t2.v3, t2.v1)]
            .contains(&(v0, v2));

        assert!(t1_has_2_to_0);
        assert!(t2_has_0_to_2);
    }
}
