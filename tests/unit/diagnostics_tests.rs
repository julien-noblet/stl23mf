use stl23mf::diagnostics::{analyze_mesh, DefectInventory};
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};

pub fn create_clean_tetrahedron() -> Mesh {
    let mut mesh = Mesh::new();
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
            x: 0.5,
            y: 0.866,
            z: 0.0,
        }, // 2
        Vertex {
            x: 0.5,
            y: 0.288,
            z: 0.816,
        }, // 3
    ];
    mesh.triangles.push(Triangle {
        vertices: [0, 2, 1],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 1, 3],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [1, 2, 3],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [2, 0, 3],
        normal: None,
    });
    mesh
}

pub fn create_broken_tetrahedron_with_hole() -> Mesh {
    let mut mesh = Mesh::new();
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
            x: 0.5,
            y: 0.866,
            z: 0.0,
        }, // 2
        Vertex {
            x: 0.5,
            y: 0.288,
            z: 0.816,
        }, // 3
    ];
    mesh.triangles.push(Triangle {
        vertices: [0, 2, 1],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [0, 1, 3],
        normal: None,
    });
    mesh.triangles.push(Triangle {
        vertices: [1, 2, 3],
        normal: None,
    });
    // Omit the 4th triangle to create a planar triangular hole (3 naked edges, 1 planar hole)
    mesh
}

#[test]
fn test_clean_tetrahedron_diagnostics() {
    let mesh = create_clean_tetrahedron();
    let analysis = analyze_mesh(&mesh);
    assert_eq!(analysis.vertex_count, 4);
    assert_eq!(analysis.triangle_count, 4);
    assert!(analysis.defects.is_defect_free());
}

#[test]
fn test_broken_tetrahedron_diagnostics() {
    let mesh = create_broken_tetrahedron_with_hole();
    let analysis = analyze_mesh(&mesh);
    assert_eq!(analysis.vertex_count, 4);
    assert_eq!(analysis.triangle_count, 3);
    assert!(!analysis.defects.is_defect_free());
    assert_eq!(analysis.defects.naked_edges, 3);
    assert_eq!(analysis.defects.planar_holes, 1);
    assert_eq!(analysis.defects.non_planar_holes, 0);
}

#[test]
fn test_defect_inventory_properties() {
    let mut defects = DefectInventory::new_zero();
    assert!(defects.is_defect_free());
    assert_eq!(defects.total_defects(), 0);

    defects.naked_edges = 3;
    defects.planar_holes = 1;
    assert!(!defects.is_defect_free());
    assert_eq!(defects.total_defects(), 4);
}
