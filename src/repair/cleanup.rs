use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};

use rayon::prelude::*;

use crate::mesh::Mesh;

/// Removes triangles that have collapsed vertex indices (fewer than 3 distinct vertices).
/// Returns the number of degenerate faces removed.
pub fn remove_degenerate_faces(mesh: &mut Mesh) -> usize {
    let initial_count = mesh.triangles.len();
    if initial_count == 0 {
        return 0;
    }

    let kept_triangles: Vec<crate::mesh::Triangle> = mesh
        .triangles
        .par_iter()
        .copied()
        .filter(|t| t.v1 != t.v2 && t.v2 != t.v3 && t.v3 != t.v1)
        .collect();

    let removed = initial_count - kept_triangles.len();
    mesh.triangles = kept_triangles;
    removed
}

/// Removes duplicate triangles and opposing back-to-back triangle pairs.
///
/// If two triangles share identical vertex indices with the same cyclic winding order,
/// the redundant duplicate is discarded.
/// If two triangles share identical vertex indices with opposite cyclic winding orders,
/// both opposing triangles are removed to eliminate phantom internal walls and heal edge degrees.
///
/// Returns the number of duplicate/opposing faces removed.
pub fn remove_duplicate_faces(mesh: &mut Mesh) -> usize {
    if mesh.triangles.is_empty() {
        return 0;
    }

    #[derive(Clone, Copy)]
    struct FaceEntry {
        key: (u32, u32, u32),
        t_idx: usize,
        is_forward: bool,
    }

    let mut entries: Vec<FaceEntry> = mesh
        .triangles
        .par_iter()
        .enumerate()
        .filter_map(|(t_idx, tri)| {
            if tri.v1 == tri.v2 || tri.v2 == tri.v3 || tri.v3 == tri.v1 {
                return None;
            }

            let mut sorted = [tri.v1, tri.v2, tri.v3];
            sorted.sort_unstable();
            let (u1, u2, u3) = (sorted[0], sorted[1], sorted[2]);

            // Check if winding order matches canonical cycle (u1 -> u2 -> u3)
            let is_forward = (tri.v1 == u1 && tri.v2 == u2 && tri.v3 == u3)
                || (tri.v1 == u2 && tri.v2 == u3 && tri.v3 == u1)
                || (tri.v1 == u3 && tri.v2 == u1 && tri.v3 == u2);

            Some(FaceEntry {
                key: (u1, u2, u3),
                t_idx,
                is_forward,
            })
        })
        .collect();

    if entries.is_empty() {
        return 0;
    }

    // Sort in parallel by canonical key, then original index to preserve deterministic order
    entries.par_sort_unstable_by(|a, b| a.key.cmp(&b.key).then_with(|| a.t_idx.cmp(&b.t_idx)));

    let to_remove: Vec<AtomicBool> = (0..mesh.triangles.len())
        .map(|_| AtomicBool::new(false))
        .collect();

    let groups: Vec<&[FaceEntry]> = entries.chunk_by(|a, b| a.key == b.key).collect();

    groups.into_par_iter().for_each(|group| {
        let mut forward = Vec::new();
        let mut reverse = Vec::new();

        for entry in group {
            if entry.is_forward {
                forward.push(entry.t_idx);
            } else {
                reverse.push(entry.t_idx);
            }
        }

        // Redundant duplicates in the same direction: keep at most one
        if forward.len() > 1 {
            for &idx in &forward[1..] {
                to_remove[idx].store(true, Ordering::Relaxed);
            }
        }
        if reverse.len() > 1 {
            for &idx in &reverse[1..] {
                to_remove[idx].store(true, Ordering::Relaxed);
            }
        }

        // If both forward and reverse faces exist, they form opposing back-to-back pairs
        let surviving_fwd = !forward.is_empty();
        let surviving_rev = !reverse.is_empty();
        if surviving_fwd && surviving_rev {
            to_remove[forward[0]].store(true, Ordering::Relaxed);
            to_remove[reverse[0]].store(true, Ordering::Relaxed);
        }
    });

    let kept_triangles: Vec<crate::mesh::Triangle> = mesh
        .triangles
        .par_iter()
        .enumerate()
        .filter_map(|(idx, &tri)| {
            if to_remove[idx].load(Ordering::Relaxed) {
                None
            } else {
                Some(tri)
            }
        })
        .collect();

    let removed_count = mesh.triangles.len() - kept_triangles.len();
    mesh.triangles = kept_triangles;
    removed_count
}

/// Identifies closed boundary loops of open edges (degree 1) and triangulates them
/// to seal holes without modifying existing vertex coordinates or lowering resolution.
///
/// Only loops with length between 3 and `max_loop_size` are capped.
/// Returns the number of holes capped.
pub fn cap_boundary_holes(mesh: &mut Mesh, max_loop_size: usize) -> usize {
    if mesh.triangles.is_empty() {
        return 0;
    }

    let max_size = if max_loop_size < 3 { 64 } else { max_loop_size };

    // Step 1: Count undirected edge occurrences
    let mut edge_counts: HashMap<(u32, u32), usize> = HashMap::new();
    for tri in &mesh.triangles {
        let u_edges = [
            (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
            (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
            (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
        ];
        for e in u_edges {
            *edge_counts.entry(e).or_default() += 1;
        }
    }

    // Step 2: Collect boundary directed edges (edges appearing in exactly 1 triangle)
    let mut outgoing: HashMap<u32, Vec<u32>> = HashMap::new();
    for tri in &mesh.triangles {
        let directed_edges = [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)];
        for (u, v) in directed_edges {
            let canon = (u.min(v), u.max(v));
            if edge_counts.get(&canon) == Some(&1) {
                outgoing.entry(u).or_default().push(v);
            }
        }
    }

    if outgoing.is_empty() {
        return 0;
    }

    // Step 3: Trace closed boundary loops
    let mut visited_edges: HashSet<(u32, u32)> = HashSet::new();
    let mut holes_capped = 0;
    let mut new_triangles = Vec::new();

    let mut existing_faces: HashSet<(u32, u32, u32)> =
        HashSet::with_capacity(mesh.triangles.len() + 64);
    for tri in &mesh.triangles {
        let mut sorted = [tri.v1, tri.v2, tri.v3];
        sorted.sort_unstable();
        existing_faces.insert((sorted[0], sorted[1], sorted[2]));
    }

    let mut start_vertices: Vec<u32> = outgoing.keys().copied().collect();
    start_vertices.sort_unstable();

    for &start_u in &start_vertices {
        let targets = match outgoing.get(&start_u) {
            Some(t) => t.clone(),
            None => continue,
        };

        for target_v in targets {
            if visited_edges.contains(&(start_u, target_v)) {
                continue;
            }

            // Trace loop
            let mut loop_verts = Vec::new();
            loop_verts.push(start_u);
            visited_edges.insert((start_u, target_v));

            let mut curr = target_v;
            let mut is_closed = false;

            while loop_verts.len() <= max_size {
                if curr == start_u {
                    is_closed = true;
                    break;
                }

                // Check for self-intersection before reaching start_u
                if loop_verts.contains(&curr) {
                    break;
                }

                loop_verts.push(curr);

                // Find next edge from curr
                let next_candidates = match outgoing.get(&curr) {
                    Some(c) => c,
                    None => break,
                };

                let unvisited: Vec<u32> = next_candidates
                    .iter()
                    .copied()
                    .filter(|&w| !visited_edges.contains(&(curr, w)))
                    .collect();

                if unvisited.len() == 1 {
                    let next = unvisited[0];
                    visited_edges.insert((curr, next));
                    curr = next;
                } else {
                    break;
                }
            }

            if is_closed && loop_verts.len() >= 3 && loop_verts.len() <= max_size {
                // Triangulate loop using fan from loop_verts[0]
                let k = loop_verts.len();
                let v0 = loop_verts[0];
                let mut candidates = Vec::new();
                let mut any_duplicate = false;

                for i in 1..k - 1 {
                    let v_curr = loop_verts[i];
                    let v_next = loop_verts[i + 1];
                    let mut sorted = [v0, v_next, v_curr];
                    sorted.sort_unstable();
                    if existing_faces.contains(&(sorted[0], sorted[1], sorted[2])) {
                        any_duplicate = true;
                        break;
                    }
                    candidates.push(crate::mesh::Triangle::new(v0, v_next, v_curr));
                }

                if !any_duplicate && !candidates.is_empty() {
                    for tri in &candidates {
                        let mut sorted = [tri.v1, tri.v2, tri.v3];
                        sorted.sort_unstable();
                        existing_faces.insert((sorted[0], sorted[1], sorted[2]));
                    }
                    new_triangles.extend(candidates);
                    holes_capped += 1;
                }
            }
        }
    }

    if !new_triangles.is_empty() {
        mesh.triangles.extend(new_triangles);
    }

    holes_capped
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

/// Discards connected components of triangles whose facet count is <= `min_faces`.
///
/// Connected components are determined by shared edges between triangles.
/// If all components in the mesh have count <= `min_faces`, the largest component
/// is preserved so that small standalone models are never wiped out entirely.
///
/// Returns the number of orphan triangles removed.
pub fn prune_orphan_islands(mesh: &mut Mesh, min_faces: usize) -> usize {
    if min_faces == 0 || mesh.triangles.is_empty() {
        return 0;
    }

    let num_triangles = mesh.triangles.len();

    // Map each undirected edge to its incident triangle indices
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

    // Build face adjacency graph across all shared edges
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); num_triangles];
    for tris in edge_to_tris.values() {
        if tris.len() >= 2 {
            for &t1 in tris {
                for &t2 in tris {
                    if t1 != t2 {
                        adj[t1].push(t2);
                    }
                }
            }
        }
    }

    // Identify connected components
    let mut visited = vec![false; num_triangles];
    let mut components: Vec<Vec<usize>> = Vec::new();

    for i in 0..num_triangles {
        if visited[i] {
            continue;
        }
        let mut comp = Vec::new();
        let mut queue = VecDeque::new();
        visited[i] = true;
        queue.push_back(i);

        while let Some(curr) = queue.pop_front() {
            comp.push(curr);
            for &nbr in &adj[curr] {
                if !visited[nbr] {
                    visited[nbr] = true;
                    queue.push_back(nbr);
                }
            }
        }
        components.push(comp);
    }

    if components.len() <= 1 {
        // If there is at most 1 component, do not prune it
        return 0;
    }

    // Find maximum component size
    let max_comp_size = components.iter().map(|c| c.len()).max().unwrap_or(0);

    let mut to_remove: HashSet<usize> = HashSet::new();
    for comp in &components {
        if comp.len() <= min_faces && comp.len() < max_comp_size {
            for &t in comp {
                to_remove.insert(t);
            }
        }
    }

    if to_remove.is_empty() {
        return 0;
    }

    let initial_count = mesh.triangles.len();
    let mut idx = 0;
    mesh.triangles.retain(|_| {
        let keep = !to_remove.contains(&idx);
        idx += 1;
        keep
    });

    initial_count - mesh.triangles.len()
}

/// Identifies degree-4 non-manifold edges where two tangent shells meet with balanced
/// winding (2 forward, 2 backward), duplicates vertices along the seam, and remaps
/// incident faces so that each shell receives independent 2-manifold degree-2 edges.
///
/// Returns the number of degree-4 seam edges split.
pub fn split_tangent_seams(mesh: &mut Mesh) -> usize {
    if mesh.triangles.is_empty() {
        return 0;
    }

    let num_triangles = mesh.triangles.len();

    // Map each undirected edge to its incident triangles and their directed orientation
    // (canon_edge) -> Vec<(triangle_idx, edge_slot, is_forward)>
    // edge_slot is 0 for (v1, v2), 1 for (v2, v3), 2 for (v3, v1)
    let mut edge_to_directed: HashMap<(u32, u32), Vec<(usize, usize, bool)>> = HashMap::new();
    for (t_idx, tri) in mesh.triangles.iter().enumerate() {
        let directed = [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)];
        for (slot, &(u, v)) in directed.iter().enumerate() {
            let canon = (u.min(v), u.max(v));
            let is_fwd = u < v;
            edge_to_directed
                .entry(canon)
                .or_default()
                .push((t_idx, slot, is_fwd));
        }
    }

    // Precalculate unit face normals for pairing
    let face_normals: Vec<[f32; 3]> = mesh
        .triangles
        .iter()
        .map(|tri| {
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
            if len > 1e-12 {
                [n[0] / len, n[1] / len, n[2] / len]
            } else {
                [0.0, 0.0, 0.0]
            }
        })
        .collect();

    let dot = |n1: [f32; 3], n2: [f32; 3]| -> f32 {
        n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2]
    };

    // 2-manifold adjacency links between triangle slots:
    // face_nbrs[tri_idx][slot] = Option<nbr_tri_idx>
    let mut face_nbrs: Vec<[Option<usize>; 3]> = vec![[None, None, None]; num_triangles];
    let mut split_edge_count = 0;

    for faces in edge_to_directed.values() {
        if faces.len() == 2 {
            let (t0, s0, _) = faces[0];
            let (t1, s1, _) = faces[1];
            face_nbrs[t0][s0] = Some(t1);
            face_nbrs[t1][s1] = Some(t0);
        } else if faces.len() == 4 {
            let mut fwd = Vec::with_capacity(2);
            let mut bwd = Vec::with_capacity(2);
            for &(t, slot, is_fwd) in faces {
                if is_fwd {
                    fwd.push((t, slot));
                } else {
                    bwd.push((t, slot));
                }
            }

            if fwd.len() == 2 && bwd.len() == 2 {
                split_edge_count += 1;
                let (f0, s_f0) = fwd[0];
                let (f1, s_f1) = fwd[1];
                let (b0, s_b0) = bwd[0];
                let (b1, s_b1) = bwd[1];

                // Option 1: (f0, b0) and (f1, b1)
                let score1 = dot(face_normals[f0], face_normals[b0])
                    + dot(face_normals[f1], face_normals[b1]);
                // Option 2: (f0, b1) and (f1, b0)
                let score2 = dot(face_normals[f0], face_normals[b1])
                    + dot(face_normals[f1], face_normals[b0]);

                let (p1, p2) = if score1 >= score2 {
                    (((f0, s_f0), (b0, s_b0)), ((f1, s_f1), (b1, s_b1)))
                } else {
                    (((f0, s_f0), (b1, s_b1)), ((f1, s_f1), (b0, s_b0)))
                };

                face_nbrs[(p1.0).0][(p1.0).1] = Some((p1.1).0);
                face_nbrs[(p1.1).0][(p1.1).1] = Some((p1.0).0);
                face_nbrs[(p2.0).0][(p2.0).1] = Some((p2.1).0);
                face_nbrs[(p2.1).0][(p2.1).1] = Some((p2.0).0);
            }
        }
    }

    if split_edge_count == 0 {
        return 0;
    }

    // Step 3: For each original vertex, partition incident triangles into sectors.
    let original_num_verts = mesh.vertices.len();
    let mut vert_to_tris: Vec<Vec<usize>> = vec![Vec::new(); original_num_verts];
    for (t_idx, tri) in mesh.triangles.iter().enumerate() {
        if (tri.v1 as usize) < original_num_verts {
            vert_to_tris[tri.v1 as usize].push(t_idx);
        }
        if (tri.v2 as usize) < original_num_verts {
            vert_to_tris[tri.v2 as usize].push(t_idx);
        }
        if (tri.v3 as usize) < original_num_verts {
            vert_to_tris[tri.v3 as usize].push(t_idx);
        }
    }

    for v_idx in 0..original_num_verts {
        let incident_tris = &vert_to_tris[v_idx];
        if incident_tris.len() <= 1 {
            continue;
        }

        let v = v_idx as u32;

        let mut visited_in_vert: HashSet<usize> = HashSet::new();
        let mut sectors: Vec<Vec<usize>> = Vec::new();

        for &t_start in incident_tris {
            if visited_in_vert.contains(&t_start) {
                continue;
            }

            let mut sector = Vec::new();
            let mut q = VecDeque::new();
            visited_in_vert.insert(t_start);
            q.push_back(t_start);

            while let Some(curr) = q.pop_front() {
                sector.push(curr);

                let tri = &mesh.triangles[curr];
                // Determine which two slots of curr are incident to original vertex v
                let slots = if tri.v1 == v {
                    [0, 2] // (v1, v2) and (v3, v1)
                } else if tri.v2 == v {
                    [0, 1] // (v1, v2) and (v2, v3)
                } else if tri.v3 == v {
                    [1, 2] // (v2, v3) and (v3, v1)
                } else {
                    continue;
                };

                for slot in slots {
                    if let Some(nbr) = face_nbrs[curr][slot] {
                        if !visited_in_vert.contains(&nbr) {
                            visited_in_vert.insert(nbr);
                            q.push_back(nbr);
                        }
                    }
                }
            }

            sectors.push(sector);
        }

        // If there are multiple disconnected sectors around vertex v,
        // sector 0 keeps vertex v, while sectors 1..K get duplicated vertices.
        if sectors.len() > 1 {
            let coord = mesh.vertices[v_idx];
            for sector in &sectors[1..] {
                let new_v = mesh.add_vertex(coord.x, coord.y, coord.z);
                for &t in sector {
                    let tri = &mut mesh.triangles[t];
                    if tri.v1 == v {
                        tri.v1 = new_v;
                    }
                    if tri.v2 == v {
                        tri.v2 = new_v;
                    }
                    if tri.v3 == v {
                        tri.v3 = new_v;
                    }
                }
            }
        }
    }

    split_edge_count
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

    #[test]
    fn test_remove_identical_duplicate_faces() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);

        // Same triangle twice (cyclic shift: 0->1->2 and 1->2->0)
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v1, v2, v0);

        assert_eq!(mesh.triangle_count(), 2);
        let removed = remove_duplicate_faces(&mut mesh);
        assert_eq!(removed, 1);
        assert_eq!(mesh.triangle_count(), 1);
    }

    #[test]
    fn test_remove_opposing_back_to_back_faces() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);

        // Forward (0, 1, 2) and Reverse (0, 2, 1)
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v2, v1);

        assert_eq!(mesh.triangle_count(), 2);
        let removed = remove_duplicate_faces(&mut mesh);
        assert_eq!(removed, 2);
        assert_eq!(mesh.triangle_count(), 0);
    }

    #[test]
    fn test_cap_boundary_holes_on_open_cube() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 1.0);
        let v5 = mesh.add_vertex(1.0, 0.0, 1.0);
        let v6 = mesh.add_vertex(1.0, 1.0, 1.0);
        let v7 = mesh.add_vertex(0.0, 1.0, 1.0);

        // 5 faces of unit cube (bottom, front, back, left, right) - top missing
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

        let capped = cap_boundary_holes(&mut mesh, 64);
        assert_eq!(capped, 1);
        assert_eq!(mesh.triangle_count(), 12);
    }

    #[test]
    fn test_prune_orphan_islands_removes_small_component() {
        let mut mesh = Mesh::new();
        // Cube: 8 vertices, 12 triangles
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
        mesh.add_triangle(v4, v5, v6);
        mesh.add_triangle(v4, v6, v7);
        mesh.add_triangle(v0, v1, v5);
        mesh.add_triangle(v0, v5, v4);
        mesh.add_triangle(v3, v7, v6);
        mesh.add_triangle(v3, v6, v2);
        mesh.add_triangle(v0, v4, v7);
        mesh.add_triangle(v0, v7, v3);
        mesh.add_triangle(v1, v2, v6);
        mesh.add_triangle(v1, v6, v5);

        // Disconnected stray triangle
        let v8 = mesh.add_vertex(100.0, 100.0, 100.0);
        let v9 = mesh.add_vertex(110.0, 100.0, 100.0);
        let v10 = mesh.add_vertex(100.0, 110.0, 100.0);
        mesh.add_triangle(v8, v9, v10);

        assert_eq!(mesh.triangle_count(), 13);
        let removed = prune_orphan_islands(&mut mesh, 4);
        assert_eq!(removed, 1);
        assert_eq!(mesh.triangle_count(), 12);
    }

    #[test]
    fn test_prune_orphan_islands_preserves_single_component() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v1, v2);

        // Even though count <= 4, it's the only component so it is preserved
        let removed = prune_orphan_islands(&mut mesh, 4);
        assert_eq!(removed, 0);
        assert_eq!(mesh.triangle_count(), 1);
    }

    #[test]
    fn test_split_tangent_seams_on_touching_cubes() {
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
        add_box(&mut mesh, 10.0, 10.0, 0.0);
        crate::repair::welding::weld_vertices(&mut mesh, 1e-4);

        // Before split: the shared edge between (10,10,0) and (10,10,10) has degree 4
        let mut edge_counts = std::collections::HashMap::new();
        for tri in &mesh.triangles {
            for (u, v) in [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)] {
                let canon = (u.min(v), u.max(v));
                *edge_counts.entry(canon).or_insert(0) += 1;
            }
        }
        let deg4_count = edge_counts.values().filter(|&&c| c == 4).count();
        assert_eq!(deg4_count, 1);

        let split = split_tangent_seams(&mut mesh);
        assert_eq!(split, 1);

        // After split: all edges must have degree 2 (completely 2-manifold)
        let mut new_edge_counts = std::collections::HashMap::new();
        for tri in &mesh.triangles {
            for (u, v) in [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)] {
                let canon = (u.min(v), u.max(v));
                *new_edge_counts.entry(canon).or_insert(0) += 1;
            }
        }
        assert!(new_edge_counts.values().all(|&c| c == 2));
    }
}
