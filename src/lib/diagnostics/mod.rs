use crate::models::mesh::{Mesh, Vertex};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DefectInventory {
    pub naked_edges: usize,
    pub planar_holes: usize,
    pub non_planar_holes: usize,
    pub non_manifold_edges: usize,
    pub inverted_normals: usize,
    pub duplicate_faces: usize,
    pub degenerate_faces: usize,
    pub disjoint_shells: usize,
}

impl DefectInventory {
    pub fn new_zero() -> Self {
        Self {
            naked_edges: 0,
            planar_holes: 0,
            non_planar_holes: 0,
            non_manifold_edges: 0,
            inverted_normals: 0,
            duplicate_faces: 0,
            degenerate_faces: 0,
            disjoint_shells: 0,
        }
    }

    pub fn is_defect_free(&self) -> bool {
        self.naked_edges == 0
            && self.planar_holes == 0
            && self.non_planar_holes == 0
            && self.non_manifold_edges == 0
            && self.inverted_normals == 0
            && self.duplicate_faces == 0
            && self.degenerate_faces == 0
            && self.disjoint_shells == 0
    }

    pub fn total_defects(&self) -> usize {
        self.naked_edges
            + self.planar_holes
            + self.non_planar_holes
            + self.non_manifold_edges
            + self.inverted_normals
            + self.duplicate_faces
            + self.degenerate_faces
            + self.disjoint_shells
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MeshAnalysis {
    pub defects: DefectInventory,
    pub vertex_count: usize,
    pub triangle_count: usize,
}

struct UnionFind {
    parent: Vec<usize>,
}

impl UnionFind {
    fn new(size: usize) -> Self {
        Self {
            parent: (0..size).collect(),
        }
    }

    fn find(&mut self, i: usize) -> usize {
        let mut root = i;
        while root != self.parent[root] {
            root = self.parent[root];
        }
        let mut curr = i;
        while curr != root {
            let next = self.parent[curr];
            self.parent[curr] = root;
            curr = next;
        }
        root
    }

    fn union(&mut self, i: usize, j: usize) {
        let root_i = self.find(i);
        let root_j = self.find(j);
        if root_i != root_j {
            self.parent[root_i] = root_j;
        }
    }
}

// Vector math helper structs
#[derive(Clone, Copy)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3 {
    fn from_vertex(v: &Vertex) -> Self {
        Self {
            x: v.x as f64,
            y: v.y as f64,
            z: v.z as f64,
        }
    }

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
            z: self.z - other.z,
        }
    }

    fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    fn magnitude(self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    fn normalize(self) -> Self {
        let m = self.magnitude();
        if m > 1e-12 {
            Self {
                x: self.x / m,
                y: self.y / m,
                z: self.z / m,
            }
        } else {
            Self {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            }
        }
    }
}

pub fn analyze_mesh(mesh: &Mesh) -> MeshAnalysis {
    let mut naked_edges = 0;
    let mut planar_holes = 0;
    let mut non_planar_holes = 0;
    let mut non_manifold_edges = 0;
    let mut inverted_normals = 0;
    let mut duplicate_faces = 0;
    let mut degenerate_faces = 0;
    let mut disjoint_shells = 0;

    let tri_count = mesh.triangles.len();
    if tri_count == 0 {
        return MeshAnalysis {
            defects: DefectInventory::new_zero(),
            vertex_count: mesh.vertices.len(),
            triangle_count: 0,
        };
    }

    // 1. Duplicate & Degenerate faces detection
    let mut face_keys: HashMap<[usize; 3], Vec<usize>> = HashMap::new();
    let mut degenerate_indices = HashSet::new();

    for (i, tri) in mesh.triangles.iter().enumerate() {
        let mut v_indices = tri.vertices;

        // Degenerate checks
        let mut is_degenerate = false;
        if v_indices[0] == v_indices[1]
            || v_indices[1] == v_indices[2]
            || v_indices[2] == v_indices[0]
        {
            is_degenerate = true;
        } else if v_indices[0] >= mesh.vertices.len()
            || v_indices[1] >= mesh.vertices.len()
            || v_indices[2] >= mesh.vertices.len()
        {
            is_degenerate = true;
        } else {
            let p0 = Vec3::from_vertex(&mesh.vertices[v_indices[0]]);
            let p1 = Vec3::from_vertex(&mesh.vertices[v_indices[1]]);
            let p2 = Vec3::from_vertex(&mesh.vertices[v_indices[2]]);
            let cross = p1.sub(p0).cross(p2.sub(p0));
            if cross.magnitude() < 1e-12 {
                is_degenerate = true;
            }
        }

        if is_degenerate {
            degenerate_faces += 1;
            degenerate_indices.insert(i);
        } else {
            v_indices.sort();
            face_keys.entry(v_indices).or_default().push(i);
        }
    }

    for occurrences in face_keys.values() {
        if occurrences.len() > 1 {
            duplicate_faces += occurrences.len() - 1;
        }
    }

    // 2. Build edge adjacency map (excluding degenerate faces to avoid false non-manifold/manifold reports)
    // Key: sorted edge vertices (u, v) with u < v. Value: list of (triangle_index, directed_u, directed_v)
    let mut edge_map: HashMap<(usize, usize), Vec<(usize, usize, usize)>> = HashMap::new();

    for (i, tri) in mesh.triangles.iter().enumerate() {
        if degenerate_indices.contains(&i) {
            continue;
        }
        let v = tri.vertices;
        let edges = [(v[0], v[1]), (v[1], v[2]), (v[2], v[0])];
        for &(u_dir, v_dir) in &edges {
            let u_sort = u_dir.min(v_dir);
            let v_sort = u_dir.max(v_dir);
            edge_map
                .entry((u_sort, v_sort))
                .or_default()
                .push((i, u_dir, v_dir));
        }
    }

    // 3. Connect manifold adjacent triangles for Shell finding
    let mut uf = UnionFind::new(tri_count);
    let mut boundary_directed_edges: HashMap<usize, usize> = HashMap::new();

    for (&(_u_sort, _v_sort), tri_shares) in &edge_map {
        if tri_shares.len() == 1 {
            naked_edges += 1;
            let (_, u_dir, v_dir) = tri_shares[0];
            boundary_directed_edges.insert(u_dir, v_dir);
        } else if tri_shares.len() == 2 {
            let (t1, u1, _v1) = tri_shares[0];
            let (t2, u2, _v2) = tri_shares[1];
            // Consistently oriented if they traverse the shared edge in opposite directions
            // i.e., u1 == u2 means both traversed in same direction (inconsistent normal)
            if u1 == u2 {
                inverted_normals += 1;
            } else {
                // Manifold connection
                uf.union(t1, t2);
            }
        } else {
            non_manifold_edges += 1;
        }
    }

    // 4. Disjoint Shells count
    let mut active_roots = HashSet::new();
    for i in 0..tri_count {
        if !degenerate_indices.contains(&i) {
            let root = uf.find(i);
            active_roots.insert(root);
        }
    }
    if active_roots.len() > 1 {
        disjoint_shells = active_roots.len() - 1;
    }

    // 5. Hole loops and Planar/Non-Planar Holes detection
    let mut visited_edges = HashSet::new();
    for &start_v in boundary_directed_edges.keys() {
        if visited_edges.contains(&start_v) {
            continue;
        }

        let mut loop_vertices = Vec::new();
        let mut curr = start_v;
        let mut loop_valid = true;

        while !visited_edges.contains(&curr) {
            visited_edges.insert(curr);
            loop_vertices.push(curr);
            if let Some(&next) = boundary_directed_edges.get(&curr) {
                curr = next;
                if curr == start_v {
                    break;
                }
            } else {
                // Dead end (should not occur in closed boundary loops)
                loop_valid = false;
                break;
            }
        }

        if loop_valid && loop_vertices.len() >= 3 {
            // Planarity Check
            let p0 = Vec3::from_vertex(&mesh.vertices[loop_vertices[0]]);
            let mut p1_opt = None;
            for &idx in &loop_vertices[1..] {
                let p = Vec3::from_vertex(&mesh.vertices[idx]);
                if p.sub(p0).magnitude() > 1e-6 {
                    p1_opt = Some(p);
                    break;
                }
            }

            if let Some(p1) = p1_opt {
                let mut p2_opt = None;
                for &idx in &loop_vertices[1..] {
                    let p = Vec3::from_vertex(&mesh.vertices[idx]);
                    let cross = p1.sub(p0).cross(p.sub(p0));
                    if cross.magnitude() > 1e-6 {
                        p2_opt = Some(p);
                        break;
                    }
                }

                if let Some(p2) = p2_opt {
                    let normal = p1.sub(p0).cross(p2.sub(p0)).normalize();
                    let mut is_planar = true;
                    for &idx in &loop_vertices {
                        let p = Vec3::from_vertex(&mesh.vertices[idx]);
                        let dist = p.sub(p0).dot(normal).abs();
                        if dist > 1e-4 {
                            is_planar = false;
                            break;
                        }
                    }
                    if is_planar {
                        planar_holes += 1;
                    } else {
                        non_planar_holes += 1;
                    }
                } else {
                    // All vertices collinear (planar)
                    planar_holes += 1;
                }
            } else {
                // All vertices coincident (planar)
                planar_holes += 1;
            }
        }
    }

    MeshAnalysis {
        defects: DefectInventory {
            naked_edges,
            planar_holes,
            non_planar_holes,
            non_manifold_edges,
            inverted_normals,
            duplicate_faces,
            degenerate_faces,
            disjoint_shells,
        },
        vertex_count: mesh.vertices.len(),
        triangle_count: tri_count,
    }
}
