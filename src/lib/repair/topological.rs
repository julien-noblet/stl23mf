use crate::error::Result;
use crate::models::mesh::{Mesh, Triangle, Vertex};
use std::collections::{HashMap, HashSet};

const WELD_EPSILON: f32 = 1e-4;
const MAX_REPAIR_PASSES: usize = 6;

pub fn repair_holes(mesh: Mesh) -> Result<Mesh> {
    repair_holes_with_profile(mesh, WELD_EPSILON, MAX_REPAIR_PASSES)
}

pub fn repair_holes_with_profile(
    mesh: Mesh,
    weld_epsilon: f32,
    max_repair_passes: usize,
) -> Result<Mesh> {
    let before_v = mesh.vertices.len();
    let mesh = weld_vertices(mesh, weld_epsilon);
    let after_v = mesh.vertices.len();
    if before_v != after_v {
        log::info!("Welding merged {} duplicate vertices", before_v - after_v);
    }

    let mut mesh = remove_degenerate_triangles(mesh);
    log::info!(
        "After degenerate removal: {} vertices, {} triangles",
        mesh.vertices.len(),
        mesh.triangles.len()
    );

    for pass in 0..max_repair_passes {
        let open_before = count_open_edges(&mesh);
        if open_before == 0 {
            log::info!("Mesh is already manifold after pass {}", pass);
            break;
        }

        let (next_mesh, added_triangles, closed_loops) = fill_boundary_holes(mesh);
        mesh = remove_degenerate_triangles(next_mesh);
        let open_after = count_open_edges(&mesh);

        log::info!(
            "Repair pass {}: {} open edges -> {} open edges, {} loops closed, {} triangles added",
            pass + 1,
            open_before,
            open_after,
            closed_loops,
            added_triangles
        );

        if added_triangles == 0 || open_after >= open_before {
            break;
        }
    }

    Ok(mesh)
}

fn weld_vertices(mesh: Mesh, epsilon: f32) -> Mesh {
    if mesh.vertices.is_empty() {
        return mesh;
    }
    let inv_eps = 1.0 / epsilon;
    let mut grid: HashMap<(i64, i64, i64), usize> = HashMap::new();
    let mut remap: Vec<usize> = vec![0usize; mesh.vertices.len()];
    let mut new_vertices: Vec<Vertex> = Vec::new();

    for (i, v) in mesh.vertices.iter().enumerate() {
        let cx = (v.x * inv_eps).floor() as i64;
        let cy = (v.y * inv_eps).floor() as i64;
        let cz = (v.z * inv_eps).floor() as i64;
        let mut found = None;
        'outer: for dx in -1i64..=1 {
            for dy in -1i64..=1 {
                for dz in -1i64..=1 {
                    if let Some(&existing_idx) = grid.get(&(cx + dx, cy + dy, cz + dz)) {
                        let ev = &new_vertices[existing_idx];
                        let dist_sq =
                            (ev.x - v.x).powi(2) + (ev.y - v.y).powi(2) + (ev.z - v.z).powi(2);
                        if dist_sq <= epsilon * epsilon {
                            found = Some(existing_idx);
                            break 'outer;
                        }
                    }
                }
            }
        }
        if let Some(existing_idx) = found {
            remap[i] = existing_idx;
        } else {
            let new_idx = new_vertices.len();
            new_vertices.push(Vertex {
                x: v.x,
                y: v.y,
                z: v.z,
            });
            grid.insert((cx, cy, cz), new_idx);
            remap[i] = new_idx;
        }
    }

    let new_triangles = mesh
        .triangles
        .into_iter()
        .map(|t| Triangle {
            vertices: [
                remap[t.vertices[0]],
                remap[t.vertices[1]],
                remap[t.vertices[2]],
            ],
            normal: t.normal,
        })
        .collect();
    Mesh {
        vertices: new_vertices,
        triangles: new_triangles,
    }
}

fn remove_degenerate_triangles(mesh: Mesh) -> Mesh {
    let vertices = &mesh.vertices;
    let triangles: Vec<Triangle> = mesh
        .triangles
        .into_iter()
        .filter(|t| {
            let [a, b, c] = t.vertices;
            if a == b || b == c || a == c {
                return false;
            }
            let va = &vertices[a];
            let vb = &vertices[b];
            let vc = &vertices[c];
            let ab = [vb.x - va.x, vb.y - va.y, vb.z - va.z];
            let ac = [vc.x - va.x, vc.y - va.y, vc.z - va.z];
            let cross_len_sq = (ab[1] * ac[2] - ab[2] * ac[1]).powi(2)
                + (ab[2] * ac[0] - ab[0] * ac[2]).powi(2)
                + (ab[0] * ac[1] - ab[1] * ac[0]).powi(2);
            cross_len_sq > 1e-12
        })
        .collect();
    Mesh {
        vertices: mesh.vertices,
        triangles,
    }
}

fn fill_boundary_holes(mut mesh: Mesh) -> (Mesh, usize, usize) {
    let boundary_edges = collect_boundary_edges(&mesh);
    log::debug!("Found {} boundary edges", boundary_edges.len());

    if boundary_edges.is_empty() {
        return (mesh, 0, 0);
    }

    let mut adjacency: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b) in &boundary_edges {
        adjacency.entry(a).or_default().push(b);
        adjacency.entry(b).or_default().push(a);
    }

    let mut used_edges: HashSet<(usize, usize)> = HashSet::new();
    let mut added_triangles = 0usize;
    let mut closed_loops = 0usize;

    // Map of sorted boundary edge to its original triangle vertices to preserve consistent normal orientation
    let mut boundary_to_tri: HashMap<(usize, usize), [usize; 3]> = HashMap::new();
    for tri in &mesh.triangles {
        let v = tri.vertices;
        let edges = [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])];
        for &(u, v_idx) in &edges {
            let u_sort = u.min(v_idx);
            let v_sort = u.max(v_idx);
            boundary_to_tri.insert((u_sort, v_sort), tri.vertices);
        }
    }

    for &(start_a, start_b) in &boundary_edges {
        let start_edge = canonical_edge(start_a, start_b);
        if used_edges.contains(&start_edge) {
            continue;
        }

        let Some(loop_vertices) = trace_boundary_loop(
            &adjacency,
            &mut used_edges,
            start_a,
            start_b,
            boundary_edges.len(),
        ) else {
            continue;
        };

        if loop_vertices.len() < 3 {
            continue;
        }

        log::debug!("Closing loop with {} vertices", loop_vertices.len());

        let centroid_index = append_centroid_vertex(&mut mesh, &loop_vertices);
        for index in 0..loop_vertices.len() {
            let current = loop_vertices[index];
            let next = loop_vertices[(index + 1) % loop_vertices.len()];

            // Determine consistent orientation
            let mut reverse = false;
            if let Some(&orig_v) = boundary_to_tri.get(&(current.min(next), current.max(next))) {
                if (orig_v[0] == current && orig_v[1] == next)
                    || (orig_v[1] == current && orig_v[2] == next)
                    || (orig_v[2] == current && orig_v[0] == next)
                {
                    reverse = true;
                }
            }

            let tri_vertices = if reverse {
                [next, current, centroid_index]
            } else {
                [current, next, centroid_index]
            };

            mesh.triangles.push(Triangle {
                vertices: tri_vertices,
                normal: None,
            });
            added_triangles += 1;
        }
        closed_loops += 1;
    }

    (mesh, added_triangles, closed_loops)
}

pub fn count_open_edges(mesh: &Mesh) -> usize {
    collect_boundary_edges(mesh).len()
}

fn collect_boundary_edges(mesh: &Mesh) -> Vec<(usize, usize)> {
    let mut edge_count: HashMap<(usize, usize), u32> = HashMap::new();
    for triangle in &mesh.triangles {
        let [a, b, c] = triangle.vertices;
        *edge_count.entry(canonical_edge(a, b)).or_insert(0) += 1;
        *edge_count.entry(canonical_edge(b, c)).or_insert(0) += 1;
        *edge_count.entry(canonical_edge(c, a)).or_insert(0) += 1;
    }

    edge_count
        .into_iter()
        .filter_map(|(edge, count)| if count == 1 { Some(edge) } else { None })
        .collect()
}

fn trace_boundary_loop(
    adjacency: &HashMap<usize, Vec<usize>>,
    used_edges: &mut HashSet<(usize, usize)>,
    start_a: usize,
    start_b: usize,
    max_steps: usize,
) -> Option<Vec<usize>> {
    let mut loop_vertices = vec![start_a, start_b];
    let mut prev = start_a;
    let mut current = start_b;
    used_edges.insert(canonical_edge(start_a, start_b));

    for _ in 0..max_steps {
        let neighbors = adjacency.get(&current)?;
        let next = neighbors
            .iter()
            .copied()
            .find(|candidate| {
                *candidate != prev && !used_edges.contains(&canonical_edge(current, *candidate))
            })
            .or_else(|| {
                if neighbors.contains(&start_a)
                    && !used_edges.contains(&canonical_edge(current, start_a))
                {
                    Some(start_a)
                } else {
                    None
                }
            });

        match next {
            Some(candidate) if candidate == start_a => {
                used_edges.insert(canonical_edge(current, candidate));
                return Some(loop_vertices);
            }
            Some(candidate) => {
                used_edges.insert(canonical_edge(current, candidate));
                loop_vertices.push(candidate);
                prev = current;
                current = candidate;
            }
            None => return None,
        }
    }

    None
}

fn append_centroid_vertex(mesh: &mut Mesh, loop_vertices: &[usize]) -> usize {
    let mut centroid = Vertex {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for vertex_index in loop_vertices {
        let vertex = &mesh.vertices[*vertex_index];
        centroid.x += vertex.x;
        centroid.y += vertex.y;
        centroid.z += vertex.z;
    }

    let scale = 1.0 / loop_vertices.len() as f32;
    centroid.x *= scale;
    centroid.y *= scale;
    centroid.z *= scale;

    mesh.vertices.push(centroid);
    mesh.vertices.len() - 1
}

fn canonical_edge(a: usize, b: usize) -> (usize, usize) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}
