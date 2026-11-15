use tempfile::tempdir;

use stl23mf::Mesh;
use stl23mf::io::{read_3mf_from_file, write_3mf_to_file};

#[test]
fn test_roundtrip_3mf_file_io() {
    let dir = tempdir().expect("Failed to create tempdir");
    let input_3mf = dir.path().join("cube_input.3mf");
    let output_3mf = dir.path().join("cube_output.3mf");

    // Build a mesh with 4 vertices and 2 triangles
    let mut initial_mesh = Mesh::new();
    let v0 = initial_mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = initial_mesh.add_vertex(100.0, 0.0, 0.0);
    let v2 = initial_mesh.add_vertex(100.0, 100.0, 0.0);
    let v3 = initial_mesh.add_vertex(0.0, 100.0, 0.0);

    initial_mesh.add_triangle(v0, v1, v2);
    initial_mesh.add_triangle(v0, v2, v3);

    // 1. Write to 3MF file
    write_3mf_to_file(&input_3mf, &initial_mesh).expect("Failed to write initial 3MF");
    assert!(input_3mf.exists());

    // 2. Read 3MF file
    let loaded_mesh = read_3mf_from_file(&input_3mf).expect("Failed to read 3MF file");
    assert_eq!(loaded_mesh.vertex_count(), 4);
    assert_eq!(loaded_mesh.triangle_count(), 2);
    assert_eq!(loaded_mesh.vertices[0], initial_mesh.vertices[0]);
    assert_eq!(loaded_mesh.vertices[1], initial_mesh.vertices[1]);
    assert_eq!(loaded_mesh.vertices[2], initial_mesh.vertices[2]);
    assert_eq!(loaded_mesh.vertices[3], initial_mesh.vertices[3]);
    assert_eq!(loaded_mesh.triangles[0], initial_mesh.triangles[0]);
    assert_eq!(loaded_mesh.triangles[1], initial_mesh.triangles[1]);

    // 3. Write back to output 3MF file
    write_3mf_to_file(&output_3mf, &loaded_mesh).expect("Failed to write output 3MF");
    assert!(output_3mf.exists());

    // 4. Read back output 3MF and verify geometry again
    let final_mesh = read_3mf_from_file(&output_3mf).expect("Failed to read output 3MF");
    assert_eq!(final_mesh.vertex_count(), 4);
    assert_eq!(final_mesh.triangle_count(), 2);
    assert_eq!(final_mesh, initial_mesh);
}
