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

/// Decomposes a set of boundary directed edges into simple, non-self-intersecting closed loops.
pub fn decompose_boundary_loops(mut outgoing: HashMap<u32, Vec<u32>>) -> Vec<Vec<u32>> {
    let mut loops = Vec::new();
    let mut start_vertices: Vec<u32> = outgoing.keys().copied().collect();
    start_vertices.sort_unstable();

    for start in start_vertices {
        while outgoing
            .get(&start)
            .map_or(false, |targets| !targets.is_empty())
        {
            let mut path: Vec<u32> = Vec::new();
            let mut pos_in_path: HashMap<u32, usize> = HashMap::new();

            path.push(start);
            pos_in_path.insert(start, 0);

            let mut curr = start;

            while let Some(targets) = outgoing.get_mut(&curr) {
                if targets.is_empty() {
                    break;
                }
                let next = targets.pop().unwrap();

                if let Some(&cycle_start_idx) = pos_in_path.get(&next) {
                    // Closed cycle found!
                    let cycle = path[cycle_start_idx..].to_vec();
                    if cycle.len() >= 3 {
                        loops.push(cycle);
                    }
                    // Clean up pos_in_path for removed segment
                    for &v in &path[cycle_start_idx..] {
                        pos_in_path.remove(&v);
                    }
                    path.truncate(cycle_start_idx);

                    if path.is_empty() {
                        break;
                    }
                    curr = *path.last().unwrap();
                } else {
                    pos_in_path.insert(next, path.len());
                    path.push(next);
                    curr = next;
                }
            }
        }
    }

    loops
}

/// Triangulates a closed 3D simple polygon loop using Best-Fit Plane projection and 2D Ear Clipping.
pub fn triangulate_ear_clipping(
    loop_verts: &[u32],
    vertices: &[crate::mesh::Vertex],
) -> Vec<crate::mesh::Triangle> {
    let n = loop_verts.len();
    if n < 3 {
        return Vec::new();
    }

    // Bounds check to prevent out-of-bounds panics on corrupt loops
    for &idx in loop_verts {
        if (idx as usize) >= vertices.len() {
            return Vec::new();
        }
    }

    if n == 3 {
        return vec![crate::mesh::Triangle::new(
            loop_verts[0],
            loop_verts[1],
            loop_verts[2],
        )];
    }

    // 1. Centroid
    let mut cx = 0.0f64;
    let mut cy = 0.0f64;
    let mut cz = 0.0f64;
    for &idx in loop_verts {
        let v = vertices[idx as usize];
        cx += v.x as f64;
        cy += v.y as f64;
        cz += v.z as f64;
    }
    let inv_n = 1.0 / (n as f64);
    cx *= inv_n;
    cy *= inv_n;
    cz *= inv_n;

    // 2. Newell's normal for 3D polygon
    let mut nx = 0.0f64;
    let mut ny = 0.0f64;
    let mut nz = 0.0f64;
    for i in 0..n {
        let cur = vertices[loop_verts[i] as usize];
        let next = vertices[loop_verts[(i + 1) % n] as usize];
        nx += (cur.y as f64 - next.y as f64) * (cur.z as f64 + next.z as f64);
        ny += (cur.z as f64 - next.z as f64) * (cur.x as f64 + next.x as f64);
        nz += (cur.x as f64 - next.x as f64) * (cur.y as f64 + next.y as f64);
    }

    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    let norm = if len > 1e-12 {
        [nx / len, ny / len, nz / len]
    } else {
        [0.0, 0.0, 1.0]
    };

    // 3. Orthonormal basis (U, V) perpendicular to norm
    let a = if norm[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let ux = a[1] * norm[2] - a[2] * norm[1];
    let uy = a[2] * norm[0] - a[0] * norm[2];
    let uz = a[0] * norm[1] - a[1] * norm[0];
    let u_len = (ux * ux + uy * uy + uz * uz).sqrt();
    let u = [ux / u_len, uy / u_len, uz / u_len];

    let vx = norm[1] * u[2] - norm[2] * u[1];
    let vy = norm[2] * u[0] - norm[0] * u[2];
    let vz = norm[0] * u[1] - norm[1] * u[0];
    let v = [vx, vy, vz];

    // 4. Project 3D points to 2D
    let mut poly2d: Vec<[f64; 2]> = Vec::with_capacity(n);
    for &idx in loop_verts {
        let pt = vertices[idx as usize];
        let dx = pt.x as f64 - cx;
        let dy = pt.y as f64 - cy;
        let dz = pt.z as f64 - cz;
        let px = dx * u[0] + dy * u[1] + dz * u[2];
        let py = dx * v[0] + dy * v[1] + dz * v[2];
        poly2d.push([px, py]);
    }

    // 5. Signed area in 2D
    let mut area = 0.0f64;
    for i in 0..n {
        let j = (i + 1) % n;
        area += poly2d[i][0] * poly2d[j][1] - poly2d[j][0] * poly2d[i][1];
    }

    // If polygon is degenerate or collinear, abort cleanly
    if area.abs() <= 1e-12 {
        return Vec::new();
    }

    let is_ccw = area >= 0.0;
    let mut active: Vec<usize> = if is_ccw {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };

    let cross_2d = |p1: [f64; 2], p2: [f64; 2], p3: [f64; 2]| -> f64 {
        (p2[0] - p1[0]) * (p3[1] - p2[1]) - (p2[1] - p1[1]) * (p3[0] - p2[0])
    };

    let point_in_triangle = |p: [f64; 2], a: [f64; 2], b: [f64; 2], c: [f64; 2]| -> bool {
        let cp1 = cross_2d(a, b, p);
        let cp2 = cross_2d(b, c, p);
        let cp3 = cross_2d(c, a, p);
        (cp1 >= -1e-12 && cp2 >= -1e-12 && cp3 >= -1e-12)
            || (cp1 <= 1e-12 && cp2 <= 1e-12 && cp3 <= 1e-12)
    };

    let mut result_indices = Vec::with_capacity(n - 2);
    let mut iterations = 0;
    let max_iter = n * 4 + 10;

    while active.len() > 3 && iterations < max_iter {
        iterations += 1;
        let k = active.len();
        let mut ear_found = false;

        for i in 0..k {
            let prev = active[(i + k - 1) % k];
            let curr = active[i];
            let next = active[(i + 1) % k];

            if cross_2d(poly2d[prev], poly2d[curr], poly2d[next]) <= 1e-12 {
                continue;
            }

            let mut has_inside = false;
            for &other in &active {
                if other != prev && other != curr && other != next {
                    if point_in_triangle(poly2d[other], poly2d[prev], poly2d[curr], poly2d[next]) {
                        has_inside = true;
                        break;
                    }
                }
            }

            if !has_inside {
                result_indices.push((prev, curr, next));
                active.remove(i);
                ear_found = true;
                break;
            }
        }

        if !ear_found {
            result_indices.push((active[k - 1], active[0], active[1]));
            active.remove(0);
        }
    }

    if active.len() > 3 {
        // Failed to reduce loop within iteration budget
        return Vec::new();
    }

    if active.len() == 3 {
        result_indices.push((active[0], active[1], active[2]));
    }

    let mut tris: Vec<crate::mesh::Triangle> = result_indices
        .into_iter()
        .map(|(i1, i2, i3)| {
            let (v1, v2, v3) = if is_ccw {
                (loop_verts[i1], loop_verts[i2], loop_verts[i3])
            } else {
                (loop_verts[i1], loop_verts[i3], loop_verts[i2])
            };
            crate::mesh::Triangle::new(v1, v2, v3)
        })
        .collect();

    // Verify orientation against loop edge direction (v0 -> v1)
    // In adjacent boundary face, the edge was v0 -> v1, so cap triangle should traverse v1 -> v0.
    if n >= 2 && !tris.is_empty() {
        let v0 = loop_verts[0];
        let v1 = loop_verts[1];
        let mut should_flip = false;
        for t in &tris {
            if (t.v1 == v0 && t.v2 == v1)
                || (t.v2 == v0 && t.v3 == v1)
                || (t.v3 == v0 && t.v1 == v1)
            {
                // Triangle traverses v0 -> v1 (same as boundary!), must flip to v1 -> v0
                should_flip = true;
                break;
            }
        }
        if should_flip {
            for t in &mut tris {
                std::mem::swap(&mut t.v2, &mut t.v3);
            }
        }
    }

    tris
}

/// Identifies simple closed boundary loops of open edges (degree 1) and triangulates them
/// using conservative fan triangulation for light repair.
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

/// Identifies closed boundary loops of open edges (degree 1), decomposes self-touching cycles,
/// and triangulates them via 2D Ear Clipping on best-fit planes for medium, max, and extra repair.
///
/// If `max_loop_size == 0`, no size limit is enforced. Otherwise, loops exceeding `max_loop_size` are skipped.
/// Returns the number of holes capped.
pub fn cap_boundary_holes_advanced(mesh: &mut Mesh, max_loop_size: usize) -> usize {
    if mesh.triangles.is_empty() {
        return 0;
    }

    let max_size = if max_loop_size == 0 {
        usize::MAX
    } else {
        max_loop_size
    };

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
    let mut edge_to_tri: HashMap<(u32, u32), usize> = HashMap::new();
    for (t_idx, tri) in mesh.triangles.iter().enumerate() {
        let directed_edges = [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)];
        for (u, v) in directed_edges {
            let canon = (u.min(v), u.max(v));
            if edge_counts.get(&canon) == Some(&1) {
                outgoing.entry(u).or_default().push(v);
                edge_to_tri.insert((u, v), t_idx);
            }
        }
    }

    if outgoing.is_empty() {
        return 0;
    }

    // Precalculate face normals for coplanarity check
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

    // Step 3: Decompose into simple cycles
    let boundary_loops = decompose_boundary_loops(outgoing);
    if boundary_loops.is_empty() {
        return 0;
    }

    let mut existing_faces: HashSet<(u32, u32, u32)> =
        HashSet::with_capacity(mesh.triangles.len() + 64);
    for tri in &mesh.triangles {
        let mut sorted = [tri.v1, tri.v2, tri.v3];
        sorted.sort_unstable();
        existing_faces.insert((sorted[0], sorted[1], sorted[2]));
    }

    let mut holes_capped = 0;
    let mut new_triangles = Vec::new();

    for loop_verts in boundary_loops {
        if loop_verts.len() < 3 || loop_verts.len() > max_size {
            continue;
        }

        let n = loop_verts.len();
        // Compute loop Newell normal
        let mut nx = 0.0f32;
        let mut ny = 0.0f32;
        let mut nz = 0.0f32;
        for i in 0..n {
            let cur = mesh.vertices[loop_verts[i] as usize];
            let next = mesh.vertices[loop_verts[(i + 1) % n] as usize];
            nx += (cur.y - next.y) * (cur.z + next.z);
            ny += (cur.z - next.z) * (cur.x + next.x);
            nz += (cur.x - next.x) * (cur.y + next.y);
        }
        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        let loop_norm = if len > 1e-12 {
            [nx / len, ny / len, nz / len]
        } else {
            [0.0, 0.0, 1.0]
        };

        // Check if loop is the outer perimeter of a flat open surface patch
        let mut coplanar_outer_count = 0;
        let mut total_checked = 0;
        for i in 0..n {
            let u = loop_verts[i];
            let v = loop_verts[(i + 1) % n];
            if let Some(&t_idx) = edge_to_tri.get(&(u, v)) {
                let n_t = face_normals[t_idx];
                let dot = n_t[0] * loop_norm[0] + n_t[1] * loop_norm[1] + n_t[2] * loop_norm[2];
                if dot > 0.5 {
                    coplanar_outer_count += 1;
                }
                total_checked += 1;
            }
        }
        if total_checked > 0 && coplanar_outer_count == total_checked {
            // Loop is an outer boundary of a flat sheet, not a hole
            continue;
        }

        let candidates = triangulate_ear_clipping(&loop_verts, &mesh.vertices);
        let mut any_duplicate = false;
        for tri in &candidates {
            let mut sorted = [tri.v1, tri.v2, tri.v3];
            sorted.sort_unstable();
            if existing_faces.contains(&(sorted[0], sorted[1], sorted[2])) {
                any_duplicate = true;
                break;
            }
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

    let dot = |n1: [f32; 3], n2: [f32; 3]| -> f32 { n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2] };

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

/// Identifies non-manifold edges of degree >= 3 and decouples them into 2-manifold
/// and/or boundary edges by pairing triangles with best-aligned normals and duplicating vertices.
///
/// Returns the number of non-manifold edges decoupled.
pub fn decouple_non_manifold_edges(mesh: &mut Mesh) -> usize {
    if mesh.triangles.is_empty() {
        return 0;
    }

    // Map each undirected edge to incident (triangle_index, is_forward)
    // is_forward = true if triangle traverses u -> v with u < v
    let mut edge_to_faces: HashMap<(u32, u32), Vec<(usize, bool)>> = HashMap::new();
    for (t_idx, tri) in mesh.triangles.iter().enumerate() {
        let directed = [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)];
        for &(u, v) in &directed {
            let canon = (u.min(v), u.max(v));
            let is_fwd = u < v;
            edge_to_faces
                .entry(canon)
                .or_default()
                .push((t_idx, is_fwd));
        }
    }

    let non_manifold_edges: Vec<((u32, u32), Vec<(usize, bool)>)> = edge_to_faces
        .into_iter()
        .filter(|(_, faces)| faces.len() >= 3)
        .collect();

    if non_manifold_edges.is_empty() {
        return 0;
    }

    // Precalculate face normals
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

    let dot = |n1: [f32; 3], n2: [f32; 3]| -> f32 { n1[0] * n2[0] + n1[1] * n2[1] + n1[2] * n2[2] };

    let decoupled_count = non_manifold_edges.len();

    for ((u, v), incident) in non_manifold_edges {
        let mut fwd = Vec::new();
        let mut bwd = Vec::new();

        for (t_idx, is_fwd) in incident {
            if is_fwd {
                fwd.push(t_idx);
            } else {
                bwd.push(t_idx);
            }
        }

        // Pair forward and backward faces greedily based on max normal dot product
        let mut groups: Vec<Vec<usize>> = Vec::new();

        while !fwd.is_empty() && !bwd.is_empty() {
            let mut best_pair = (0, 0);
            let mut best_score = f32::NEG_INFINITY;

            for (i, &f_idx) in fwd.iter().enumerate() {
                for (j, &b_idx) in bwd.iter().enumerate() {
                    let score = dot(face_normals[f_idx], face_normals[b_idx]);
                    if score > best_score {
                        best_score = score;
                        best_pair = (i, j);
                    }
                }
            }

            let f_face = fwd.remove(best_pair.0);
            let b_face = bwd.remove(best_pair.1);
            groups.push(vec![f_face, b_face]);
        }

        // Any remaining forward or backward faces become independent groups
        for f_face in fwd {
            groups.push(vec![f_face]);
        }
        for b_face in bwd {
            groups.push(vec![b_face]);
        }

        // Group 0 keeps the original vertices (u, v).
        // Groups 1..K get duplicated vertices for u and v.
        let u_coord = mesh.vertices[u as usize];
        let v_coord = mesh.vertices[v as usize];

        for group in &groups[1..] {
            let new_u = mesh.add_vertex(u_coord.x, u_coord.y, u_coord.z);
            let new_v = mesh.add_vertex(v_coord.x, v_coord.y, v_coord.z);

            for &t_idx in group {
                let tri = &mut mesh.triangles[t_idx];
                if tri.v1 == u {
                    tri.v1 = new_u;
                } else if tri.v1 == v {
                    tri.v1 = new_v;
                }

                if tri.v2 == u {
                    tri.v2 = new_u;
                } else if tri.v2 == v {
                    tri.v2 = new_v;
                }

                if tri.v3 == u {
                    tri.v3 = new_u;
                } else if tri.v3 == v {
                    tri.v3 = new_v;
                }
            }
        }
    }

    decoupled_count
}

/// Adaptively stitches adjacent open boundary edges separated by at most `max_gap`.
///
/// Pairs boundary edges running antiparallel to each other within `max_gap`,
/// subdivides edges where vertices project onto opposing segments, and adds
/// bridging triangles closing the seams.
///
/// Returns the number of bridging triangles added.
pub fn stitch_boundary_gaps(mesh: &mut Mesh, max_gap: f32) -> usize {
    if mesh.triangles.is_empty() || max_gap <= 0.0 {
        return 0;
    }

    // Step 1: Subdivide boundary edges where opposing boundary vertices project onto them
    let mut subdivision_happened = true;
    let mut total_added_triangles = 0;

    let mut split_passes = 0;
    while subdivision_happened && split_passes < 3 {
        split_passes += 1;
        subdivision_happened = false;

        let mut directed_edges: HashMap<(u32, u32), (usize, u32)> = HashMap::new();
        for (t_idx, tri) in mesh.triangles.iter().enumerate() {
            directed_edges.insert((tri.v1, tri.v2), (t_idx, tri.v3));
            directed_edges.insert((tri.v2, tri.v3), (t_idx, tri.v1));
            directed_edges.insert((tri.v3, tri.v1), (t_idx, tri.v2));
        }

        let mut boundary_edges: Vec<(u32, u32, usize, u32)> = Vec::new();
        let mut boundary_verts_set: HashSet<u32> = HashSet::new();

        for (&(u, v), &(t_idx, w)) in &directed_edges {
            if !directed_edges.contains_key(&(v, u)) {
                boundary_edges.push((u, v, t_idx, w));
                boundary_verts_set.insert(u);
                boundary_verts_set.insert(v);
            }
        }

        if boundary_edges.is_empty() {
            break;
        }

        let boundary_verts: Vec<u32> = boundary_verts_set.into_iter().collect();
        let mut splits: HashMap<usize, (u32, u32, u32, u32)> = HashMap::new();
        let max_gap_sq = max_gap * max_gap;

        for &(u, v, t_idx, w) in &boundary_edges {
            if splits.contains_key(&t_idx) {
                continue;
            }

            let p_u = mesh.vertices[u as usize];
            let p_v = mesh.vertices[v as usize];
            let dx = p_v.x - p_u.x;
            let dy = p_v.y - p_u.y;
            let dz = p_v.z - p_u.z;
            let len_sq = dx * dx + dy * dy + dz * dz;
            if len_sq < 1e-10 {
                continue;
            }

            for &p_idx in &boundary_verts {
                if p_idx == u || p_idx == v || p_idx == w {
                    continue;
                }

                let p = mesh.vertices[p_idx as usize];
                let vx = p.x - p_u.x;
                let vy = p.y - p_u.y;
                let vz = p.z - p_u.z;

                let dot = vx * dx + vy * dy + vz * dz;
                let t = dot / len_sq;

                if t > 0.05 && t < 0.95 {
                    let proj_x = p_u.x + t * dx;
                    let proj_y = p_u.y + t * dy;
                    let proj_z = p_u.z + t * dz;

                    let dist_sq =
                        (p.x - proj_x).powi(2) + (p.y - proj_y).powi(2) + (p.z - proj_z).powi(2);

                    if dist_sq <= max_gap_sq {
                        splits.insert(t_idx, (u, v, w, p_idx));
                        subdivision_happened = true;
                        break;
                    }
                }
            }
        }

        if !splits.is_empty() {
            let mut new_triangles = Vec::with_capacity(mesh.triangles.len() + splits.len());
            for (t_idx, tri) in mesh.triangles.iter().enumerate() {
                if let Some(&(u, v, _w, p_idx)) = splits.get(&t_idx) {
                    let t1 = if tri.v1 == u && tri.v2 == v {
                        crate::mesh::Triangle::new(u, p_idx, tri.v3)
                    } else if tri.v2 == u && tri.v3 == v {
                        crate::mesh::Triangle::new(tri.v1, u, p_idx)
                    } else {
                        crate::mesh::Triangle::new(p_idx, tri.v2, u)
                    };
                    let t2 = if tri.v1 == u && tri.v2 == v {
                        crate::mesh::Triangle::new(p_idx, v, tri.v3)
                    } else if tri.v2 == u && tri.v3 == v {
                        crate::mesh::Triangle::new(tri.v1, p_idx, v)
                    } else {
                        crate::mesh::Triangle::new(v, tri.v2, p_idx)
                    };
                    new_triangles.push(t1);
                    new_triangles.push(t2);
                } else {
                    new_triangles.push(*tri);
                }
            }
            mesh.triangles = new_triangles;
        }
    }

    // Step 2: Extract remaining boundary edges and stitch matching opposing pairs
    let mut directed_edges: HashMap<(u32, u32), usize> = HashMap::new();
    for (t_idx, tri) in mesh.triangles.iter().enumerate() {
        directed_edges.insert((tri.v1, tri.v2), t_idx);
        directed_edges.insert((tri.v2, tri.v3), t_idx);
        directed_edges.insert((tri.v3, tri.v1), t_idx);
    }

    let mut open_edges: Vec<(u32, u32, usize)> = Vec::new();
    for (&(u, v), &t_idx) in &directed_edges {
        if !directed_edges.contains_key(&(v, u)) {
            open_edges.push((u, v, t_idx));
        }
    }

    if open_edges.is_empty() {
        return total_added_triangles;
    }

    struct EdgeInfo {
        u: u32,
        v: u32,
        t_idx: usize,
        mid: [f32; 3],
        dir: [f32; 3],
        len: f32,
    }

    let edge_infos: Vec<EdgeInfo> = open_edges
        .into_iter()
        .map(|(u, v, t_idx)| {
            let pu = mesh.vertices[u as usize];
            let pv = mesh.vertices[v as usize];
            let dir = [pv.x - pu.x, pv.y - pu.y, pv.z - pu.z];
            let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
            let mid = [
                0.5 * (pu.x + pv.x),
                0.5 * (pu.y + pv.y),
                0.5 * (pu.z + pv.z),
            ];
            EdgeInfo {
                u,
                v,
                t_idx,
                mid,
                dir,
                len,
            }
        })
        .collect();

    let mut matched: HashSet<usize> = HashSet::new();
    let mut pairs_to_stitch: Vec<(usize, usize)> = Vec::new();

    let max_gap_sq = max_gap * max_gap;

    for (i, ea) in edge_infos.iter().enumerate() {
        if matched.contains(&i) || ea.len < 1e-8 {
            continue;
        }

        let mut best_j = None;
        let mut best_dist_sq = max_gap_sq;

        for (j, eb) in edge_infos.iter().enumerate() {
            if i == j || matched.contains(&j) || eb.len < 1e-8 {
                continue;
            }
            if ea.t_idx == eb.t_idx {
                continue;
            }

            let dot = ea.dir[0] * eb.dir[0] + ea.dir[1] * eb.dir[1] + ea.dir[2] * eb.dir[2];
            if dot >= 0.0 {
                continue;
            }

            let dx = ea.mid[0] - eb.mid[0];
            let dy = ea.mid[1] - eb.mid[1];
            let dz = ea.mid[2] - eb.mid[2];
            let dist_sq = dx * dx + dy * dy + dz * dz;

            if dist_sq < best_dist_sq {
                best_dist_sq = dist_sq;
                best_j = Some(j);
            }
        }

        if let Some(j) = best_j {
            matched.insert(i);
            matched.insert(j);
            pairs_to_stitch.push((i, j));
        }
    }

    for (i, j) in pairs_to_stitch {
        let ea = &edge_infos[i];
        let eb = &edge_infos[j];
        let u_a = ea.u;
        let v_a = ea.v;
        let u_b = eb.u;
        let v_b = eb.v;

        if (u_a == v_b && v_a == u_b) || (u_a == u_b && v_a == v_b) {
            continue;
        }

        if u_a == v_b {
            mesh.add_triangle(u_a, u_b, v_a);
            total_added_triangles += 1;
        } else if v_a == u_b {
            mesh.add_triangle(u_a, v_b, v_a);
            total_added_triangles += 1;
        } else {
            let pu_a = mesh.vertices[u_a as usize];
            let pv_a = mesh.vertices[v_a as usize];
            let pu_b = mesh.vertices[u_b as usize];
            let pv_b = mesh.vertices[v_b as usize];

            let d1_sq =
                (pu_a.x - pu_b.x).powi(2) + (pu_a.y - pu_b.y).powi(2) + (pu_a.z - pu_b.z).powi(2);
            let d2_sq =
                (pv_a.x - pv_b.x).powi(2) + (pv_a.y - pv_b.y).powi(2) + (pv_a.z - pv_b.z).powi(2);

            if d1_sq <= d2_sq {
                mesh.add_triangle(u_a, u_b, v_a);
                mesh.add_triangle(u_a, v_b, u_b);
            } else {
                mesh.add_triangle(u_a, v_b, v_a);
                mesh.add_triangle(v_a, v_b, u_b);
            }
            total_added_triangles += 2;
        }
    }

    total_added_triangles
}

/// Discards open-surface connected components whose surface area is less than
/// `max_area_fraction` of the total mesh surface area (default 0.001 = 0.1%).
///
/// An open-surface shell is a connected component of triangles containing at least
/// one open boundary edge (degree 1). Closed watertight shells are never pruned.
/// If all components are open and below the threshold, the largest component
/// is preserved so that the mesh is never completely eliminated.
///
/// Returns the number of triangles removed.
pub fn prune_open_surface_shells(mesh: &mut Mesh, max_area_fraction: f64) -> usize {
    if mesh.triangles.is_empty() || max_area_fraction <= 0.0 {
        return 0;
    }

    let num_triangles = mesh.triangles.len();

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

    let mut tri_areas = Vec::with_capacity(num_triangles);
    let mut total_mesh_area = 0.0f64;

    for tri in &mesh.triangles {
        let p1 = mesh.vertices[tri.v1 as usize];
        let p2 = mesh.vertices[tri.v2 as usize];
        let p3 = mesh.vertices[tri.v3 as usize];

        let ax = (p2.x - p1.x) as f64;
        let ay = (p2.y - p1.y) as f64;
        let az = (p2.z - p1.z) as f64;

        let bx = (p3.x - p1.x) as f64;
        let by = (p3.y - p1.y) as f64;
        let bz = (p3.z - p1.z) as f64;

        let cx = ay * bz - az * by;
        let cy = az * bx - ax * bz;
        let cz = ax * by - ay * bx;

        let area = 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
        tri_areas.push(area);
        total_mesh_area += area;
    }

    if total_mesh_area <= 1e-12 {
        return 0;
    }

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
            let tri = &mesh.triangles[curr];
            let u_edges = [
                (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
                (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
                (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
            ];

            for e in u_edges {
                if let Some(neighbors) = edge_to_tris.get(&e) {
                    for &nbr in neighbors {
                        if !visited[nbr] {
                            visited[nbr] = true;
                            queue.push_back(nbr);
                        }
                    }
                }
            }
        }

        components.push(comp);
    }

    let mut candidates_to_remove: Vec<usize> = Vec::new();
    let mut max_comp_idx = 0;
    let mut max_comp_area = 0.0f64;

    for (c_idx, comp) in components.iter().enumerate() {
        let mut comp_area = 0.0f64;
        let mut has_open_edge = false;

        for &t_idx in comp {
            comp_area += tri_areas[t_idx];
            let tri = &mesh.triangles[t_idx];
            let u_edges = [
                (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
                (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
                (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
            ];
            for e in u_edges {
                if let Some(neighbors) = edge_to_tris.get(&e) {
                    if neighbors.len() == 1 {
                        has_open_edge = true;
                    }
                }
            }
        }

        if comp_area > max_comp_area {
            max_comp_area = comp_area;
            max_comp_idx = c_idx;
        }

        if has_open_edge && (comp_area / total_mesh_area) < max_area_fraction {
            candidates_to_remove.push(c_idx);
        }
    }

    if candidates_to_remove.is_empty() {
        return 0;
    }

    let mut remove_set: HashSet<usize> = candidates_to_remove.into_iter().collect();
    if remove_set.len() == components.len() {
        remove_set.remove(&max_comp_idx);
    }

    if remove_set.is_empty() {
        return 0;
    }

    let mut triangles_to_remove: HashSet<usize> = HashSet::new();
    for &c_idx in &remove_set {
        for &t_idx in &components[c_idx] {
            triangles_to_remove.insert(t_idx);
        }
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

    #[test]
    fn test_decompose_boundary_loops_figure8() {
        // Figure-8 with shared vertex 1:
        // Cycle 1: 1 -> 2 -> 3 -> 1
        // Cycle 2: 1 -> 4 -> 5 -> 1
        let mut outgoing: HashMap<u32, Vec<u32>> = HashMap::new();
        outgoing.entry(1).or_default().push(2);
        outgoing.entry(2).or_default().push(3);
        outgoing.entry(3).or_default().push(1);
        outgoing.entry(1).or_default().push(4);
        outgoing.entry(4).or_default().push(5);
        outgoing.entry(5).or_default().push(1);

        let loops = decompose_boundary_loops(outgoing);
        assert_eq!(loops.len(), 2);
        assert!(loops.iter().all(|l| l.len() == 3));
    }

    #[test]
    fn test_triangulate_ear_clipping_concave_l_shape() {
        let mut mesh = Mesh::new();
        // L-shaped polygon (6 vertices)
        // (0,0), (2,0), (2,1), (1,1), (1,2), (0,2)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(2.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(2.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v4 = mesh.add_vertex(1.0, 2.0, 0.0);
        let v5 = mesh.add_vertex(0.0, 2.0, 0.0);

        let loop_verts = vec![v0, v1, v2, v3, v4, v5];
        let triangles = triangulate_ear_clipping(&loop_verts, &mesh.vertices);

        // A 6-vertex polygon must triangulate into exactly 6 - 2 = 4 triangles
        assert_eq!(triangles.len(), 4);
    }

    #[test]
    fn test_triangulate_ear_clipping_guards() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(2.0, 0.0, 0.0);
        let v3 = mesh.add_vertex(3.0, 0.0, 0.0);

        // Collinear vertices (area == 0) should return empty triangles rather than degenerate faces
        let collinear_loop = vec![v0, v1, v2, v3];
        let tris = triangulate_ear_clipping(&collinear_loop, &mesh.vertices);
        assert!(
            tris.is_empty(),
            "Collinear loop should abort cleanly with 0 triangles"
        );

        // Loop referencing non-existent vertex index should return empty without panicking
        let oob_loop = vec![v0, v1, 999];
        let tris_oob = triangulate_ear_clipping(&oob_loop, &mesh.vertices);
        assert!(
            tris_oob.is_empty(),
            "Out-of-bounds loop should abort cleanly without panicking"
        );
    }

    #[test]
    fn test_decouple_degree3_t_junction() {
        let mut mesh = Mesh::new();
        // Three triangles meeting along edge (v0, v1)
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v3 = mesh.add_vertex(0.0, -10.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 10.0);

        // T1 and T2 form a flat plane z=0
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v1, v0, v3);
        // T3 is vertical partition z > 0
        mesh.add_triangle(v0, v1, v4);

        let initial_verts = mesh.vertex_count();
        assert_eq!(initial_verts, 5);

        let decoupled = decouple_non_manifold_edges(&mut mesh);
        assert_eq!(decoupled, 1);

        // After decoupling, T3 has separate duplicated vertices for v0 and v1
        assert_eq!(mesh.vertex_count(), 7);

        // Verify no edge has degree >= 3
        let mut edge_counts = HashMap::new();
        for tri in &mesh.triangles {
            for (u, v) in [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)] {
                let canon = (u.min(v), u.max(v));
                *edge_counts.entry(canon).or_insert(0) += 1;
            }
        }
        assert!(edge_counts.values().all(|&c| c <= 2));
    }

    #[test]
    fn test_stitch_boundary_gaps_disconnected_abutting_quads() {
        let mut mesh = Mesh::new();
        // Quad 1: [0, 1] x [0, 1], z = 0
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 1.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v2, v3);

        // Quad 2: [1.02, 2.02] x [0, 1], z = 0 (narrow gap of 0.02 along x)
        let v4 = mesh.add_vertex(1.02, 0.0, 0.0);
        let v5 = mesh.add_vertex(2.02, 0.0, 0.0);
        let v6 = mesh.add_vertex(2.02, 1.0, 0.0);
        let v7 = mesh.add_vertex(1.02, 1.0, 0.0);
        mesh.add_triangle(v4, v5, v6);
        mesh.add_triangle(v4, v6, v7);

        assert_eq!(mesh.triangle_count(), 4);

        // Gap is 0.02, threshold is 0.05
        let stitched = stitch_boundary_gaps(&mut mesh, 0.05);
        assert!(stitched > 0);
        assert_eq!(mesh.triangle_count(), 6);

        // Check that the seam between Quad 1 and Quad 2 is now closed:
        // Edge (1, 2) on Quad 1 and Edge (7, 4) on Quad 2 now have degree 2
        let mut edge_counts = HashMap::new();
        for tri in &mesh.triangles {
            for (u, v) in [(tri.v1, tri.v2), (tri.v2, tri.v3), (tri.v3, tri.v1)] {
                let canon = (u.min(v), u.max(v));
                *edge_counts.entry(canon).or_insert(0) += 1;
            }
        }

        assert_eq!(*edge_counts.get(&(v1.min(v2), v1.max(v2))).unwrap(), 2);
        assert_eq!(*edge_counts.get(&(v4.min(v7), v4.max(v7))).unwrap(), 2);
    }

    #[test]
    fn test_prune_open_surface_shells() {
        let mut mesh = Mesh::new();
        // Cube: 8 vertices, 12 triangles (closed 2-manifold shell, area = 600)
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

        // Tiny open detached triangle (area = 0.5, which is 0.5 / 600.5 ~= 0.08% < 0.1%)
        let v8 = mesh.add_vertex(50.0, 50.0, 50.0);
        let v9 = mesh.add_vertex(51.0, 50.0, 50.0);
        let v10 = mesh.add_vertex(50.0, 51.0, 50.0);
        mesh.add_triangle(v8, v9, v10);

        assert_eq!(mesh.triangle_count(), 13);

        let removed = prune_open_surface_shells(&mut mesh, 0.001);
        assert_eq!(removed, 1);
        assert_eq!(mesh.triangle_count(), 12);

        // Verify standalone open shell is preserved if it's the only component
        let mut single_open_mesh = Mesh::new();
        let u0 = single_open_mesh.add_vertex(0.0, 0.0, 0.0);
        let u1 = single_open_mesh.add_vertex(1.0, 0.0, 0.0);
        let u2 = single_open_mesh.add_vertex(0.0, 1.0, 0.0);
        single_open_mesh.add_triangle(u0, u1, u2);

        let removed_single = prune_open_surface_shells(&mut single_open_mesh, 0.001);
        assert_eq!(removed_single, 0);
        assert_eq!(single_open_mesh.triangle_count(), 1);
    }

    #[test]
    fn test_remove_degenerate_faces_all_variants() {
        let mut empty = Mesh::new();
        assert_eq!(remove_degenerate_faces(&mut empty), 0);

        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v1, v2); // valid
        mesh.add_triangle(v0, v0, v1); // v1 == v2
        mesh.add_triangle(v0, v1, v1); // v2 == v3
        mesh.add_triangle(v0, v1, v0); // v3 == v1
        mesh.add_triangle(v0, v0, v0); // all equal

        assert_eq!(remove_degenerate_faces(&mut mesh), 4);
        assert_eq!(mesh.triangle_count(), 1);
    }

    #[test]
    fn test_remove_duplicate_faces_multiplicity_and_empty() {
        let mut empty = Mesh::new();
        assert_eq!(remove_duplicate_faces(&mut empty), 0);

        // 3 identical forward copies -> keeps 1, removes 2
        let mut mesh3 = Mesh::new();
        let v0 = mesh3.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh3.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh3.add_vertex(0.0, 1.0, 0.0);
        mesh3.add_triangle(v0, v1, v2);
        mesh3.add_triangle(v1, v2, v0);
        mesh3.add_triangle(v2, v0, v1);
        assert_eq!(remove_duplicate_faces(&mut mesh3), 2);
        assert_eq!(mesh3.triangle_count(), 1);

        // 2 forward + 1 reverse + 1 degenerate -> removes all 3 non-degenerate opposing/duplicate faces
        let mut mesh_mix = Mesh::new();
        let a = mesh_mix.add_vertex(0.0, 0.0, 0.0);
        let b = mesh_mix.add_vertex(1.0, 0.0, 0.0);
        let c = mesh_mix.add_vertex(0.0, 1.0, 0.0);
        mesh_mix.add_triangle(a, b, c);
        mesh_mix.add_triangle(b, c, a);
        mesh_mix.add_triangle(a, c, b);
        mesh_mix.add_triangle(a, a, b); // degenerate ignored by duplicate pass
        assert_eq!(remove_duplicate_faces(&mut mesh_mix), 3);
        assert_eq!(mesh_mix.triangle_count(), 1);
    }

    #[test]
    fn test_cap_boundary_holes_edge_cases_and_multiple_holes() {
        use crate::test_helpers::make_cube;

        let mut empty = Mesh::new();
        assert_eq!(cap_boundary_holes(&mut empty, 64), 0);

        // Open non-closed chain (1 triangle has 3 boundary edges forming closed loop of size 3,
        // wait: test max_loop_size < 3 fallback to 64 and skipping loop > max_loop_size)
        let mut open_quad = Mesh::new();
        let v0 = open_quad.add_vertex(0.0, 0.0, 0.0);
        let v1 = open_quad.add_vertex(1.0, 0.0, 0.0);
        let v2 = open_quad.add_vertex(1.0, 1.0, 0.0);
        let v3 = open_quad.add_vertex(0.0, 1.0, 0.0);
        open_quad.add_triangle(v0, v1, v2);
        open_quad.add_triangle(v0, v2, v3);
        // Loop has 4 vertices; max_loop_size = 3 should skip it
        assert_eq!(cap_boundary_holes(&mut open_quad, 3), 0);
        // max_loop_size < 3 falls back to 64, and duplicate prevention skips single tri etc.
        let mut cube_2_holes = make_cube([0.0, 0.0, 0.0], 10.0);
        // Remove bottom (0,1) and top (2,3) faces -> 2 separate 4-vertex holes
        cube_2_holes.triangles.drain(0..4);
        assert_eq!(cube_2_holes.triangle_count(), 8);

        let capped = cap_boundary_holes(&mut cube_2_holes, 0); // 0 -> falls back to 64
        assert_eq!(capped, 2);
        assert_eq!(cube_2_holes.triangle_count(), 12);
    }

    #[test]
    fn test_cap_boundary_holes_advanced_direct_paths() {
        use crate::test_helpers::{make_open_cube, make_subdivided_plane};

        let mut empty = Mesh::new();
        assert_eq!(cap_boundary_holes_advanced(&mut empty, 0), 0);

        // Flat open surface patch outer perimeter must NOT be capped
        let mut flat = make_subdivided_plane(2, 1.0);
        assert_eq!(cap_boundary_holes_advanced(&mut flat, 0), 0);
        assert_eq!(flat.triangle_count(), 8);

        // Large 80-vertex open prism (missing top cap): skipped at max=50, capped at max=0
        let n = 80usize;
        let mut prism = Mesh::new();
        let center_bot = prism.add_vertex(0.0, 0.0, 0.0);
        let mut bot_ring = Vec::with_capacity(n);
        let mut top_ring = Vec::with_capacity(n);
        for i in 0..n {
            let ang = 2.0 * std::f32::consts::PI * (i as f32) / (n as f32);
            bot_ring.push(prism.add_vertex(10.0 * ang.cos(), 10.0 * ang.sin(), 0.0));
            top_ring.push(prism.add_vertex(10.0 * ang.cos(), 10.0 * ang.sin(), 5.0));
        }
        for i in 0..n {
            let j = (i + 1) % n;
            // Bottom cap (normal -Z)
            prism.add_triangle(center_bot, bot_ring[j], bot_ring[i]);
            // Side wall quads (normal outward)
            prism.add_triangle(bot_ring[i], bot_ring[j], top_ring[j]);
            prism.add_triangle(bot_ring[i], top_ring[j], top_ring[i]);
        }
        assert_eq!(cap_boundary_holes_advanced(&mut prism.clone(), 50), 0);
        assert_eq!(cap_boundary_holes_advanced(&mut prism, 0), 1);
        let health = crate::repair::diagnostics::MeshHealth::analyze(&prism);
        assert!(health.is_watertight);

        // 3D figure-8 boundary: two open cubes sharing a corner vertex (0, 0, 1)
        // where the shared junction vertex has the lowest index (4) on the boundary.
        let mut fig8 = make_open_cube([0.0, 0.0, 0.0], 1.0);
        let c2 = make_open_cube([-1.0, -1.0, 0.0], 1.0);
        let off = fig8.vertex_count() as u32;
        fig8.vertices.extend(c2.vertices);
        for t in c2.triangles {
            fig8.add_triangle(t.v1 + off, t.v2 + off, t.v3 + off);
        }
        crate::repair::welding::weld_vertices(&mut fig8, 1e-4);
        let capped_fig8 = cap_boundary_holes_advanced(&mut fig8, 0);
        assert_eq!(capped_fig8, 2);
    }

    #[test]
    fn test_triangulate_ear_clipping_cw_ccw_and_self_intersecting() {
        let mut mesh = Mesh::new();
        // CW square in XY plane -> must trigger reverse ordering and orientation check
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(0.0, 2.0, 0.0);
        let v2 = mesh.add_vertex(2.0, 2.0, 0.0);
        let v3 = mesh.add_vertex(2.0, 0.0, 0.0);

        let tris = triangulate_ear_clipping(&[v0, v1, v2, v3], &mesh.vertices);
        assert_eq!(tris.len(), 2);
        // Must traverse v1 -> v0 (opposite of loop edge v0 -> v1)
        let has_rev = tris.iter().any(|t| {
            (t.v1 == v1 && t.v2 == v0) || (t.v2 == v1 && t.v3 == v0) || (t.v3 == v1 && t.v1 == v0)
        });
        assert!(has_rev);

        // n < 3 and n == 3
        assert!(triangulate_ear_clipping(&[v0, v1], &mesh.vertices).is_empty());
        assert_eq!(
            triangulate_ear_clipping(&[v0, v1, v2], &mesh.vertices).len(),
            1
        );

        // Self-intersecting bowtie polygon: must terminate gracefully without hanging
        let mut bowtie_mesh = Mesh::new();
        let b0 = bowtie_mesh.add_vertex(0.0, 0.0, 0.0);
        let b1 = bowtie_mesh.add_vertex(2.0, 2.0, 0.0);
        let b2 = bowtie_mesh.add_vertex(2.0, 0.0, 0.0);
        let b3 = bowtie_mesh.add_vertex(0.0, 2.0, 0.0);
        let _ = triangulate_ear_clipping(&[b0, b1, b2, b3], &bowtie_mesh.vertices);
    }

    #[test]
    fn test_remove_non_manifold_sheets_preserves_non_coplanar_and_free_boundary() {
        use crate::test_helpers::make_cube;

        let mut empty = Mesh::new();
        assert_eq!(remove_non_manifold_sheets(&mut empty), 0);

        // Non-coplanar 2-triangle ridge inside a cube attached to non-manifold edges: must NOT be removed
        let mut mesh = make_cube([0.0, 0.0, 0.0], 10.0);
        let mid_raised = mesh.add_vertex(5.0, 5.0, 5.0);
        // Attach two triangles on different planes sharing edge (0, mid_raised) and base edges (0,2), (2,6)
        mesh.add_triangle(0, 2, mid_raised);
        mesh.add_triangle(2, 6, mid_raised);
        let count_before = mesh.triangle_count();
        assert_eq!(remove_non_manifold_sheets(&mut mesh), 0);
        assert_eq!(mesh.triangle_count(), count_before);

        // Coplanar sheet with one free degree-1 boundary edge (fin) must be preserved
        let mut fin_mesh = make_cube([0.0, 0.0, 0.0], 10.0);
        let tip = fin_mesh.add_vertex(20.0, 5.0, 0.0);
        fin_mesh.add_triangle(1, tip, 2);
        assert_eq!(remove_non_manifold_sheets(&mut fin_mesh), 0);
    }

    #[test]
    fn test_prune_orphan_islands_edge_cases() {
        use crate::test_helpers::make_cube;

        let mut empty = Mesh::new();
        assert_eq!(prune_orphan_islands(&mut empty, 4), 0);

        let mut cube = make_cube([0.0, 0.0, 0.0], 10.0);
        assert_eq!(prune_orphan_islands(&mut cube, 0), 0);
        // Single large component -> preserved
        assert_eq!(prune_orphan_islands(&mut cube, 4), 0);

        // All components <= min_faces -> largest preserved
        let mut all_small = Mesh::new();
        let a0 = all_small.add_vertex(0.0, 0.0, 0.0);
        let a1 = all_small.add_vertex(1.0, 0.0, 0.0);
        let a2 = all_small.add_vertex(0.0, 1.0, 0.0);
        let a3 = all_small.add_vertex(1.0, 1.0, 0.0);
        all_small.add_triangle(a0, a1, a2);
        all_small.add_triangle(a0, a2, a3); // component of size 2
        let b0 = all_small.add_vertex(10.0, 0.0, 0.0);
        let b1 = all_small.add_vertex(11.0, 0.0, 0.0);
        let b2 = all_small.add_vertex(10.0, 1.0, 0.0);
        all_small.add_triangle(b0, b1, b2); // component of size 1
        assert_eq!(prune_orphan_islands(&mut all_small, 4), 1);
        assert_eq!(all_small.triangle_count(), 2);

        // Two large bodies + 2 stray islands -> only 2 islands removed
        let mut two_bodies = make_cube([0.0, 0.0, 0.0], 10.0);
        let c2 = make_cube([20.0, 0.0, 0.0], 10.0);
        let off = two_bodies.vertex_count() as u32;
        two_bodies.vertices.extend(c2.vertices);
        for t in c2.triangles {
            two_bodies.add_triangle(t.v1 + off, t.v2 + off, t.v3 + off);
        }
        for k in 0..2 {
            let base = 50.0 + (k as f32) * 10.0;
            let p0 = two_bodies.add_vertex(base, 0.0, 0.0);
            let p1 = two_bodies.add_vertex(base + 1.0, 0.0, 0.0);
            let p2 = two_bodies.add_vertex(base, 1.0, 0.0);
            two_bodies.add_triangle(p0, p1, p2);
        }
        assert_eq!(prune_orphan_islands(&mut two_bodies, 4), 2);
        assert_eq!(two_bodies.triangle_count(), 24);
    }

    #[test]
    fn test_split_tangent_seams_and_decouple_edge_cases() {
        let mut empty = Mesh::new();
        assert_eq!(split_tangent_seams(&mut empty), 0);
        assert_eq!(decouple_non_manifold_edges(&mut empty), 0);

        // Unbalanced degree-4 edge (3 forward, 1 backward) -> split_tangent_seams ignores it
        let mut unbal = Mesh::new();
        let v0 = unbal.add_vertex(0.0, 0.0, 0.0);
        let v1 = unbal.add_vertex(10.0, 0.0, 0.0);
        let a = unbal.add_vertex(0.0, 5.0, 0.0);
        let b = unbal.add_vertex(0.0, -5.0, 0.0);
        let c = unbal.add_vertex(0.0, 0.0, 5.0);
        let d = unbal.add_vertex(0.0, 0.0, -5.0);
        unbal.add_triangle(v0, v1, a); // fwd
        unbal.add_triangle(v0, v1, b); // fwd
        unbal.add_triangle(v0, v1, c); // fwd
        unbal.add_triangle(v1, v0, d); // bwd
        assert_eq!(split_tangent_seams(&mut unbal), 0);

        // Degree-5 junction + degree-3 all-forward decoupled cleanly to <= 2 per edge
        let mut deg5 = Mesh::new();
        let u0 = deg5.add_vertex(0.0, 0.0, 0.0);
        let u1 = deg5.add_vertex(10.0, 0.0, 0.0);
        for k in 0..5 {
            let ang = (k as f32) * 1.1;
            let p = deg5.add_vertex(5.0, ang.cos() * 5.0, ang.sin() * 5.0);
            if k % 2 == 0 {
                deg5.add_triangle(u0, u1, p);
            } else {
                deg5.add_triangle(u1, u0, p);
            }
        }
        assert_eq!(decouple_non_manifold_edges(&mut deg5), 1);

        let mut deg3_fwd = Mesh::new();
        let w0 = deg3_fwd.add_vertex(0.0, 0.0, 0.0);
        let w1 = deg3_fwd.add_vertex(10.0, 0.0, 0.0);
        let q0 = deg3_fwd.add_vertex(0.0, 5.0, 0.0);
        let q1 = deg3_fwd.add_vertex(0.0, -5.0, 0.0);
        let q2 = deg3_fwd.add_vertex(0.0, 0.0, 5.0);
        deg3_fwd.add_triangle(w0, w1, q0);
        deg3_fwd.add_triangle(w0, w1, q1);
        deg3_fwd.add_triangle(w0, w1, q2);
        assert_eq!(decouple_non_manifold_edges(&mut deg3_fwd), 1);
        let health = crate::repair::diagnostics::MeshHealth::analyze(&deg3_fwd);
        assert_eq!(health.non_manifold_edges, 0);
    }

    #[test]
    fn test_stitch_boundary_gaps_subdivision_and_guards() {
        let mut empty = Mesh::new();
        assert_eq!(stitch_boundary_gaps(&mut empty, 0.05), 0);

        // Mismatched T-junction boundary:
        // Left quad [0, 1] x [0, 2] has 1 edge (1,0)->(1,2).
        // Right strip [1.02, 2.02] x [0, 2] is split at y=1 -> edges (1.02,2)->(1.02,1) and (1.02,1)->(1.02,0).
        let mut tjunc = Mesh::new();
        let l0 = tjunc.add_vertex(0.0, 0.0, 0.0);
        let l1 = tjunc.add_vertex(1.0, 0.0, 0.0);
        let l2 = tjunc.add_vertex(1.0, 2.0, 0.0);
        let l3 = tjunc.add_vertex(0.0, 2.0, 0.0);
        tjunc.add_triangle(l0, l1, l2);
        tjunc.add_triangle(l0, l2, l3);

        let r0 = tjunc.add_vertex(1.02, 0.0, 0.0);
        let r1 = tjunc.add_vertex(2.02, 0.0, 0.0);
        let r2 = tjunc.add_vertex(2.02, 1.0, 0.0);
        let r3 = tjunc.add_vertex(1.02, 1.0, 0.0);
        let r4 = tjunc.add_vertex(2.02, 2.0, 0.0);
        let r5 = tjunc.add_vertex(1.02, 2.0, 0.0);
        tjunc.add_triangle(r0, r1, r2);
        tjunc.add_triangle(r0, r2, r3);
        tjunc.add_triangle(r3, r2, r4);
        tjunc.add_triangle(r3, r4, r5);

        assert_eq!(stitch_boundary_gaps(&mut tjunc.clone(), 0.0), 0);
        assert_eq!(stitch_boundary_gaps(&mut tjunc.clone(), 0.005), 0); // gap > threshold

        let added = stitch_boundary_gaps(&mut tjunc, 0.05);
        assert!(
            added >= 2,
            "Expected Phase 1 subdivision + Phase 2 bridging triangles, got {}",
            added
        );
        // Phase 1 split the left triangle so total triangles > initial (6) + bridging (>= 2)
        assert!(tjunc.triangle_count() >= 9);

        // Shared endpoint bridging (u_a == v_b -> 1 bridging triangle)
        let mut shared_ep = Mesh::new();
        let p0 = shared_ep.add_vertex(0.0, 0.0, 0.0);
        let p1 = shared_ep.add_vertex(1.0, 0.0, 0.0);
        let p2 = shared_ep.add_vertex(0.0, 1.0, 0.0);
        let p3 = shared_ep.add_vertex(1.0, 0.02, 0.0);
        let p4 = shared_ep.add_vertex(0.0, 1.0, 1.0);
        shared_ep.add_triangle(p0, p1, p2); // boundary edge (p0 -> p1)
        shared_ep.add_triangle(p3, p0, p4); // opposing boundary edge (p3 -> p0) with u_a == v_b == p0
        let added_ep = stitch_boundary_gaps(&mut shared_ep, 0.05);
        assert_eq!(added_ep, 1);
    }

    #[test]
    fn test_prune_open_surface_shells_preserves_small_closed_and_guards() {
        use crate::test_helpers::make_cube;

        let mut empty = Mesh::new();
        assert_eq!(prune_open_surface_shells(&mut empty, 0.001), 0);

        let mut large_plus_tiny_closed = make_cube([0.0, 0.0, 0.0], 100.0);
        assert_eq!(
            prune_open_surface_shells(&mut large_plus_tiny_closed, 0.0),
            0
        );

        // Add tiny CLOSED cube (area = 0.06 vs 60_000 -> << 0.1%, yet closed => MUST NOT be pruned)
        let tiny_closed = make_cube([200.0, 0.0, 0.0], 0.1);
        let off = large_plus_tiny_closed.vertex_count() as u32;
        large_plus_tiny_closed.vertices.extend(tiny_closed.vertices);
        for t in tiny_closed.triangles {
            large_plus_tiny_closed.add_triangle(t.v1 + off, t.v2 + off, t.v3 + off);
        }
        assert_eq!(
            prune_open_surface_shells(&mut large_plus_tiny_closed, 0.001),
            0
        );
        assert_eq!(large_plus_tiny_closed.triangle_count(), 24);

        // Two open disconnected triangles where one is larger than the other -> largest preserved even with max_area_fraction = 1.0
        let mut two_open = Mesh::new();
        let a0 = two_open.add_vertex(0.0, 0.0, 0.0);
        let a1 = two_open.add_vertex(10.0, 0.0, 0.0);
        let a2 = two_open.add_vertex(0.0, 10.0, 0.0);
        two_open.add_triangle(a0, a1, a2);
        let b0 = two_open.add_vertex(20.0, 0.0, 0.0);
        let b1 = two_open.add_vertex(21.0, 0.0, 0.0);
        let b2 = two_open.add_vertex(20.0, 1.0, 0.0);
        two_open.add_triangle(b0, b1, b2);
        assert_eq!(prune_open_surface_shells(&mut two_open, 0.99), 1);
        assert_eq!(two_open.triangle_count(), 1);
    }
}
