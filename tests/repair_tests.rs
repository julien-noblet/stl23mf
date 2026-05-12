use stl23mf::models::mesh::{Mesh, Triangle, Vertex};

pub fn create_broken_mesh() -> Mesh {
    let mut mesh = Mesh::new();
    // A simple cube missing one triangle (a hole)
    mesh.vertices = vec![
        Vertex { x: 0.0, y: 0.0, z: 0.0 }, // 0
        Vertex { x: 1.0, y: 0.0, z: 0.0 }, // 1
        Vertex { x: 1.0, y: 1.0, z: 0.0 }, // 2
        Vertex { x: 0.0, y: 1.0, z: 0.0 }, // 3
        Vertex { x: 0.0, y: 0.0, z: 1.0 }, // 4
        Vertex { x: 1.0, y: 0.0, z: 1.0 }, // 5
        Vertex { x: 1.0, y: 1.0, z: 1.0 }, // 2
        Vertex { x: 0.0, y: 1.0, z: 1.0 }, // 3
    ];
    
    // Bottom
    mesh.triangles.push(Triangle { vertices: [0, 1, 2], normal: None });
    mesh.triangles.push(Triangle { vertices: [0, 2, 3], normal: None });
    // Top
    mesh.triangles.push(Triangle { vertices: [4, 6, 5], normal: None });
    mesh.triangles.push(Triangle { vertices: [4, 7, 6], normal: None });
    // Front
    mesh.triangles.push(Triangle { vertices: [0, 5, 1], normal: None });
    // Missing: mesh.triangles.push(Triangle { vertices: [0, 4, 5], normal: None }); // HOLE
    
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use stl23mf::repair::topological::repair_holes;

    #[test]
    fn test_hole_filling() {
        let mesh = create_broken_mesh();
        assert!(mesh.triangles.len() < 12); // A cube has 12 triangles
        
        let repaired = repair_holes(mesh).expect("Repair failed");
        // For a cube, it should now have 12 triangles
        assert_eq!(repaired.triangles.len(), 12);
    }
}
