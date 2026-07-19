use std::process::Command;
use stl23mf::conversion::stl::write_stl;
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use tempfile::tempdir;

pub fn create_broken_tetrahedron() -> Mesh {
    let mut mesh = Mesh::new();
    mesh.vertices = vec![
        Vertex { x: 0.0, y: 0.0, z: 0.0 }, // 0
        Vertex { x: 1.0, y: 0.0, z: 0.0 }, // 1
        Vertex { x: 0.5, y: 0.866, z: 0.0 }, // 2
        Vertex { x: 0.5, y: 0.288, z: 0.816 }, // 3
    ];
    // Push only 3 triangles (leaving one open face) to make it broken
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
    mesh
}

#[test]
fn test_cli_progress_json() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("input.stl");
    let output_path = dir.path().join("output.3mf");
    let mesh = create_broken_tetrahedron();
    write_stl(&input_path, &mesh).unwrap();

    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "stl23mf",
            "--",
            input_path.to_str().unwrap(),
            "--log-format",
            "json",
            "--paranoid",
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    assert!(output.status.success());
    let stdout_str = String::from_utf8_lossy(&output.stdout);

    let mut found_progress = false;
    for line in stdout_str.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parsed: serde_json::Value = serde_json::from_str(line).unwrap_or_default();
        if parsed.get("event").and_then(|e| e.as_str()) == Some("voxel_progress") {
            found_progress = true;
            let data = parsed.get("data").unwrap();
            assert!(data.get("stage").is_some());
            assert!(data.get("progress").is_some());
            assert_eq!(data.get("file").and_then(|f| f.as_str()), Some("input.stl"));
        }
    }
    assert!(found_progress, "Did not emit voxel_progress JSON log events");
}

#[test]
fn test_cli_progress_non_tty_no_escape_sequences() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("input.stl");
    let output_path = dir.path().join("output.3mf");
    let mesh = create_broken_tetrahedron();
    write_stl(&input_path, &mesh).unwrap();

    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "stl23mf",
            "--",
            input_path.to_str().unwrap(),
            "--paranoid",
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    assert!(output.status.success());
    let stderr_str = String::from_utf8_lossy(&output.stderr);

    // In a non-TTY environment, visual cursor codes like \r (carriage return) or \x1b must not be generated.
    assert!(!stderr_str.contains("\r"), "Should not contain carriage returns");
    assert!(!stderr_str.contains("\x1b"), "Should not contain ANSI escape sequences");
}
