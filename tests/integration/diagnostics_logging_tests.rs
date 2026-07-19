use std::process::Command;
use stl23mf::conversion::stl::write_stl;
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use tempfile::tempdir;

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

#[test]
fn test_cli_diagnostics_json_structure() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("input.stl");
    let output_path = dir.path().join("output.3mf");
    let mesh = create_clean_tetrahedron();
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
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    assert!(output.status.success());
    let stdout_str = String::from_utf8_lossy(&output.stdout);

    // Check that we can parse each line of stdout as a valid JSON LogEntry structure
    let mut parsed_any = false;
    for line in stdout_str.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let parsed: serde_json::Value =
            serde_json::from_str(line).expect("Failed to parse stdout line as JSON");

        assert!(parsed.get("timestamp").is_some());
        assert!(parsed.get("level").is_some());
        assert!(parsed.get("event").is_some());

        let event = parsed.get("event").unwrap().as_str().unwrap();
        if event == "mesh_analysis" {
            let data = parsed.get("data").unwrap();
            assert_eq!(data.get("vertex_count").unwrap().as_u64(), Some(4));
            assert_eq!(data.get("triangle_count").unwrap().as_u64(), Some(4));
            parsed_any = true;
        }
    }
    assert!(parsed_any, "Did not find mesh_analysis JSON event");
}
