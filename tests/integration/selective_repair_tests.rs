use std::process::Command;
use stl23mf::conversion::stl::write_stl;
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use tempfile::tempdir;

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
        vertices: [0, 0, 1],
        normal: None,
    }); // degenerate
    mesh
}

#[test]
fn test_cli_dependent_defect_blocked_exit_code() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("input.stl");
    let output_path = dir.path().join("output.3mf");
    let mesh = create_mesh_with_degenerate_and_hole();
    write_stl(&input_path, &mesh).unwrap();

    // Run CLI requesting hole filling, but unselecting degenerate faces.
    // This must exit with code 3 (dependent defect conflict).
    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "stl23mf",
            "--",
            input_path.to_str().unwrap(),
            "--repair-only",
            "planar-holes",
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    assert_eq!(output.status.code(), Some(3));
}
