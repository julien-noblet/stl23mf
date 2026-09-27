use std::collections::{HashMap, HashSet, VecDeque};

use crate::mesh::Mesh;

/// Removes triangles that have collapsed vertex indices (fewer than 3 distinct vertices).
/// Returns the number of degenerate faces removed.
pub fn remove_degenerate_faces(mesh: &mut Mesh) -> usize {
    let initial_count = mesh.triangles.len();

    mesh.triangles.retain(|t| {
        // Collapsed vertex indices (topologically invalid elements with < 3 distinct vertices)
        t.v1 != t.v2 && t.v2 != t.v3 && t.v3 != t.v1
    });

    initial_count - mesh.triangles.len()
}

/// Detects and removes non-manifold internal sheets/fins from the mesh.
/// A non-manifold internal sheet is a connected component of triangles linked by 2-manifold edges
/// whose constituent triangles are coplanar and all of whose boundary edges connect to non-manifold
/// edges (degree >= 3) in the enclosing mesh.
///
/// Returns the number of internal triangles removed.
pub fn remove_non_manifold_sheets(mesh: &mut Mesh) -> usize {
    if mesh.triangles.is_empty() {
        return 0;
    }

    // Step 1: Map each undirected edge to its incident triangle indices.
    let mut edge_to_tris: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (t_idx, tri) in mesh.triangles.iter().enumerate() {
        let u_edges = [
            (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
            (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
            (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
        ];
        for e in u_edges {
            edge_to_tris.entry(e).or_default().push(t_idx);
        }
    }

    // If there are no non-manifold edges (all edges have count <= 2), nothing to do.
    let has_non_manifold_edges = edge_to_tris.values().any(|tris| tris.len() > 2);
    if !has_non_manifold_edges {
        return 0;
    }

    // Step 2: Build face adjacency graph using only 2-manifold edges (edges with exactly 2 faces).
    let num_triangles = mesh.triangles.len();
    let mut manifold_adj: Vec<Vec<usize>> = vec![Vec::new(); num_triangles];
    for tris in edge_to_tris.values() {
        if tris.len() == 2 {
            manifold_adj[tris[0]].push(tris[1]);
            manifold_adj[tris[1]].push(tris[0]);
        }
    }

    // Step 3: Decompose into connected components (patches) via manifold edges.
    let mut comp_id = vec![None; num_triangles];
    let mut comp_members: Vec<Vec<usize>> = Vec::new();

    for i in 0..num_triangles {
        if comp_id[i].is_some() {
            continue;
        }
        let cid = comp_members.len();
        let mut q = VecDeque::new();
        q.push_back(i);
        comp_id[i] = Some(cid);
        let mut members = Vec::new();

        while let Some(curr) = q.pop_front() {
            members.push(curr);
            for &nbr in &manifold_adj[curr] {
                if comp_id[nbr].is_none() {
                    comp_id[nbr] = Some(cid);
                    q.push_back(nbr);
                }
            }
        }
        comp_members.push(members);
    }

    // Step 4: Identify candidate internal sheets / fins.
    // A component is an internal sheet if:
    // a) All triangles in the component are coplanar (all face normals are parallel within tolerance).
    // b) The component has boundary edges (not a closed standalone shell).
    // c) Every boundary edge of the component connects to a non-manifold edge in the mesh (total degree >= 3).
    let mut triangles_to_remove: HashSet<usize> = HashSet::new();

    for members in &comp_members {
        // Check coplanarity
        let mut is_coplanar = true;
        let mut ref_normal: Option<[f32; 3]> = None;

        for &t in members {
            let tri = &mesh.triangles[t];
            let v1 = mesh.vertices[tri.v1 as usize];
            let v2 = mesh.vertices[tri.v2 as usize];
            let v3 = mesh.vertices[tri.v3 as usize];
            let e1 = [v2.x - v1.x, v2.y - v1.y, v2.z - v1.z];
            let e2 = [v3.x - v1.x, v3.y - v1.y, v3.z - v1.z];
            let n = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len > 1e-6 {
                let unit = [n[0] / len, n[1] / len, n[2] / len];
                if let Some(rn) = ref_normal {
                    let dot = rn[0] * unit[0] + rn[1] * unit[1] + rn[2] * unit[2];
                    if (dot.abs() - 1.0).abs() > 1e-3 {
                        is_coplanar = false;
                        break;
                    }
                } else {
                    ref_normal = Some(unit);
                }
            }
        }

        if !is_coplanar {
            continue;
        }

        // Count edge occurrences within the component
        let mut comp_edge_count: HashMap<(u32, u32), usize> = HashMap::new();
        for &t in members {
            let tri = &mesh.triangles[t];
            let u_edges = [
                (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
                (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
                (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
            ];
            for e in u_edges {
                *comp_edge_count.entry(e).or_insert(0) += 1;
            }
        }

        // A boundary edge of the component appears in exactly 1 triangle of the component.
        let mut has_boundary = false;
        let mut all_boundaries_non_manifold = true;

        for (e, &count_in_comp) in &comp_edge_count {
            if count_in_comp == 1 {
                has_boundary = true;
                let total_degree = edge_to_tris.get(e).map(|v| v.len()).unwrap_or(0);
                if total_degree < 3 {
                    all_boundaries_non_manifold = false;
                    break;
                }
            }
        }

        if has_boundary && all_boundaries_non_manifold {
            for &t in members {
                triangles_to_remove.insert(t);
            }
        }
    }

    if triangles_to_remove.is_empty() {
        return 0;
    }

    let initial_count = mesh.triangles.len();
    let mut idx = 0;
    mesh.triangles.retain(|_| {
        let keep = !triangles_to_remove.contains(&idx);
        idx += 1;
        keep
    });

    initial_count - mesh.triangles.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Triangle;

    #[test]
    fn test_remove_collapsed_triangles() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);

        // Valid triangle
        mesh.add_triangle(v0, v1, v2);
        // Collapsed indices triangle
        mesh.add_triangle(v0, v1, v0);

        assert_eq!(mesh.triangle_count(), 2);
        let removed = remove_degenerate_faces(&mut mesh);
        assert_eq!(removed, 1);
        assert_eq!(mesh.triangle_count(), 1);
        assert_eq!(mesh.triangles[0], Triangle::new(v0, v1, v2));
    }

    #[test]
    fn test_preserve_non_collapsed_triangles() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(2.0, 0.0, 0.0); // Collinear with v0 and v1, but 3 distinct vertices

        mesh.add_triangle(v0, v1, v2);
        assert_eq!(mesh.triangle_count(), 1);

        let removed = remove_degenerate_faces(&mut mesh);
        assert_eq!(removed, 0);
        assert_eq!(mesh.triangle_count(), 1);
    }

    #[test]
    fn test_remove_coplanar_internal_sheet() {
        let mut mesh = Mesh::new();
        // Create a unit cube (8 vertices, 12 triangles)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 1.0);
        let v5 = mesh.add_vertex(1.0, 0.0, 1.0);
        let v6 = mesh.add_vertex(1.0, 1.0, 1.0);
        let v7 = mesh.add_vertex(0.0, 1.0, 1.0);

        // 6 faces of the cube (12 triangles)
        // bottom (z=0)
        mesh.add_triangle(v0, v2, v1);
        mesh.add_triangle(v0, v3, v2);
        // top (z=1)
        mesh.add_triangle(v4, v5, v6);
        mesh.add_triangle(v4, v6, v7);
        // front (y=0)
        mesh.add_triangle(v0, v1, v5);
        mesh.add_triangle(v0, v5, v4);
        // back (y=1)
        mesh.add_triangle(v3, v6, v2);
        mesh.add_triangle(v3, v7, v6);
        // left (x=0)
        mesh.add_triangle(v0, v4, v7);
        mesh.add_triangle(v0, v7, v3);
        // right (x=1)
        mesh.add_triangle(v1, v2, v6);
        mesh.add_triangle(v1, v6, v5);

        assert_eq!(mesh.triangle_count(), 12);

        // Now add an internal diagonal sheet across the cube (v0, v2, v6, v4)
        // This quad has 4 boundary edges: (v0, v2), (v2, v6), (v6, v4), (v4, v0).
        // Notice each of these 4 edges already belongs to 2 faces of the cube,
        // so with the sheet, their degree becomes 3 (non-manifold).
        mesh.add_triangle(v0, v2, v6);
        mesh.add_triangle(v0, v6, v4);

        assert_eq!(mesh.triangle_count(), 14);

        let removed = remove_non_manifold_sheets(&mut mesh);
        assert_eq!(removed, 2);
        assert_eq!(mesh.triangle_count(), 12);
    }

    #[test]
    fn test_preserve_open_sheet_with_free_boundaries() {
        let mut mesh = Mesh::new();
        // Standalone flat quad (2 triangles)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);

        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v2, v3);

        assert_eq!(mesh.triangle_count(), 2);
        // Boundaries have degree 1 (< 3), so it must NOT be removed.
        let removed = remove_non_manifold_sheets(&mut mesh);
        assert_eq!(removed, 0);
        assert_eq!(mesh.triangle_count(), 2);
    }
}
