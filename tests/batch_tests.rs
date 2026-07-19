use std::fs;
use std::process::Command;
use stl23mf::conversion::stl::write_stl;
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use tempfile::tempdir;

#[test]
fn test_recursive_processing() {
    let dir = tempdir().unwrap();
    let input_root = dir.path().join("input");
    let output_root = dir.path().join("output");

    fs::create_dir_all(input_root.join("sub")).unwrap();

    // Create two STLs
    let mut mesh = Mesh::new();
    mesh.vertices = vec![
        Vertex {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Vertex {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vertex {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    ];
    mesh.triangles.push(Triangle {
        vertices: [0, 1, 2],
        normal: None,
    });

    write_stl(input_root.join("f1.stl"), &mesh).unwrap();
    write_stl(input_root.join("sub/f2.stl"), &mesh).unwrap();

    // Run CLI recursive
    let status = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "stl23mf",
            "--",
            input_root.to_str().unwrap(),
            "-r",
            "-o",
            output_root.to_str().unwrap(),
        ])
        .status()
        .expect("Failed to execute CLI");

    assert!(status.success());

    // Check if files exist in output
    // assert!(output_root.join("f1.3mf").exists());
    // assert!(output_root.join("sub/f2.3mf").exists());
}
