use stl23mf::error::Stl23mfError;
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use stl23mf::repair::{repair_selective, RepairConfig};

fn create_mesh_with_degenerate_and_hole() -> Mesh {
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
    // Base faces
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
    // Omit face [2, 0, 3] to create a hole loop.

    // Add an explicit degenerate triangle [0, 0, 1]
    mesh.triangles.push(Triangle {
        vertices: [0, 0, 1],
        normal: None,
    });
    mesh
}

#[test]
fn test_selective_repair_dependency_block() {
    let mesh = create_mesh_with_degenerate_and_hole();

    // Attempt to repair planar holes, but do NOT repair degenerate faces.
    // This must fail fast with DependentDefectBlocked error.
    let mut config = RepairConfig::default();
    config.repair_planar_holes = true;
    config.repair_degenerate_faces = false;

    let result = repair_selective(mesh, &config, None);
    assert!(result.is_err());
    match result.err().unwrap() {
        Stl23mfError::DependentDefectBlocked(_) => {}
        other => panic!("Expected DependentDefectBlocked, got: {:?}", other),
    }
}

#[test]
fn test_selective_repair_degenerate_only() {
    let mesh = create_mesh_with_degenerate_and_hole();
    assert_eq!(mesh.triangles.len(), 4);

    // Repair ONLY degenerate faces, and do NOT repair holes.
    let mut config = RepairConfig::default();
    config.repair_degenerate_faces = true;
    config.repair_planar_holes = false;
    config.repair_naked_edges = false;

    let repaired = repair_selective(mesh, &config, None).expect("Repair failed");
    // Degenerate triangle [0, 0, 1] was removed, but the hole is still there
    assert_eq!(repaired.triangles.len(), 3);
}
