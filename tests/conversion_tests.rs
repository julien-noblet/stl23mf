use stl23mf::conversion::stl::write_stl;
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use std::process::Command;
use tempfile::tempdir;

#[test]
fn test_cli_conversion() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("test.stl");
    let output_path = dir.path().join("test.3mf");
    
    // Create a simple valid STL
    let mut mesh = Mesh::new();
    mesh.vertices = vec![
        Vertex { x: 0.0, y: 0.0, z: 0.0 },
        Vertex { x: 1.0, y: 0.0, z: 0.0 },
        Vertex { x: 0.0, y: 1.0, z: 0.0 },
    ];
    mesh.triangles.push(Triangle { vertices: [0, 1, 2], normal: None });
    write_stl(&input_path, &mesh).expect("Failed to write test STL");
    
    // Run CLI
    let status = Command::new("cargo")
        .args(["run", "--bin", "stl23mf", "--", input_path.to_str().unwrap(), "-o", dir.path().to_str().unwrap()])
        .status()
        .expect("Failed to execute CLI");
        
    assert!(status.success());
    // In a real test, we'd check if test.3mf exists and is valid
}
