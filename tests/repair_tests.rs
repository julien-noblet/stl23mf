use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use stl23mf::repair::topological::repair_holes;

pub fn create_broken_mesh() -> Mesh {
    let mut mesh = Mesh::new();
    // A cube missing exactly one triangle (index 1, 6, 5 on the right face)
    mesh.vertices = vec![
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
    ];

    // Bottom (2)
    mesh.triangles.push(Triangle {
        vertices: [0, 2, 1],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 3, 2],
        normal: None,
    });
    // Top (2)
    mesh.triangles.push(Triangle {
        vertices: [4, 5, 6],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [4, 6, 7],
        normal: None,
    });
    // Front (2)
    mesh.triangles.push(Triangle {
        vertices: [0, 1, 5],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 5, 4],
        normal: None,
    });
    // Back (2)
    mesh.triangles.push(Triangle {
        vertices: [3, 6, 2],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [3, 7, 6],
        normal: None,
    });
    // Left (2)
    mesh.triangles.push(Triangle {
        vertices: [0, 4, 7],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 7, 3],
        normal: None,
    });
    // Right (1) - missing [1, 6, 5]
    mesh.triangles.push(Triangle {
        vertices: [1, 2, 6],
        normal: None,
    });

    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hole_filling() {
        let mesh = create_broken_mesh();
        assert_eq!(mesh.triangles.len(), 11);

        let repaired = repair_holes(mesh).expect("Repair failed");
        // Centroid repair adds 3 triangles for the 3-edge triangular hole.
        // So total is 11 + 3 = 14 triangles.
        assert_eq!(repaired.triangles.len(), 14);
    }
}
