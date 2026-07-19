use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use stl23mf::repair::voxel::repair_voxel;

pub fn create_non_manifold_mesh() -> Mesh {
    let mut mesh = Mesh::new();
    // Two cubes sharing only one edge (non-manifold)
    // Cube 1 (vertices 0-7)
    mesh.vertices.extend(vec![
        Vertex {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }, // 0
        Vertex {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }, // 1
        Vertex {
            x: 1.0,
            y: 1.0,
            z: 0.0,
        }, // 2
        Vertex {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }, // 3
        Vertex {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }, // 4
        Vertex {
            x: 1.0,
            y: 0.0,
            z: 1.0,
        }, // 5
        Vertex {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        }, // 6
        Vertex {
            x: 0.0,
            y: 1.0,
            z: 1.0,
        }, // 7
    ]);
    // Cube 2 (vertices 8-15)
    mesh.vertices.extend(vec![
        Vertex {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }, // 8 (same coordinates as 1)
        Vertex {
            x: 2.0,
            y: 0.0,
            z: 0.0,
        }, // 9
        Vertex {
            x: 2.0,
            y: 1.0,
            z: 0.0,
        }, // 10
        Vertex {
            x: 1.0,
            y: 1.0,
            z: 0.0,
        }, // 11 (same coordinates as 2)
        Vertex {
            x: 1.0,
            y: 0.0,
            z: 1.0,
        }, // 12
        Vertex {
            x: 2.0,
            y: 0.0,
            z: 1.0,
        }, // 13
        Vertex {
            x: 2.0,
            y: 1.0,
            z: 1.0,
        }, // 14
        Vertex {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        }, // 15
    ]);

    // Cube 1 triangles
    mesh.triangles.push(Triangle {
        vertices: [0, 2, 1],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 3, 2],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [4, 5, 6],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [4, 6, 7],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 1, 5],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 5, 4],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [3, 6, 2],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [3, 7, 6],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 4, 7],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 7, 3],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [1, 2, 6],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [1, 6, 5],
        normal: None,
    });

    // Cube 2 triangles
    mesh.triangles.push(Triangle {
        vertices: [8, 10, 9],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [8, 11, 10],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [12, 13, 14],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [12, 14, 15],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [8, 9, 13],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [8, 13, 12],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [11, 14, 10],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [11, 15, 14],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [8, 12, 15],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [8, 15, 11],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [9, 10, 14],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [9, 14, 13],
        normal: None,
    });

    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_voxel_repair() {
        let mesh = create_non_manifold_mesh();
        // Resolution of 0.1 to be fast and coarse
        let repaired = repair_voxel(mesh, Some(0.1)).expect("Voxel repair failed");

        // Voxel repair should produce a manifold mesh with triangles
        assert!(repaired.vertices.len() > 0);
        assert!(repaired.triangles.len() > 0);
    }
}
