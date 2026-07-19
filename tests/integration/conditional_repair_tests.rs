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
    // Omit the 4th triangle to create a planar triangular hole
    mesh
}

#[test]
fn test_cli_argument_mutual_exclusion() {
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
            "--input",
            input_path.to_str().unwrap(),
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn test_cli_named_input_success() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("input.stl");
    let output_path = dir.path().join("output.3mf");
    let mesh = create_broken_tetrahedron_with_hole();
    write_stl(&input_path, &mesh).unwrap();

    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "stl23mf",
            "--",
            "--input",
            input_path.to_str().unwrap(),
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    if !output.status.success() {
        panic!(
            "CLI run failed!\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(output_path.exists());
}

#[test]
fn test_cli_invalid_repair_only_flag() {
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
            "--repair-only",
            "invalid-defect-type",
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn test_cli_valid_repair_only_flag_success() {
    let dir = tempdir().unwrap();
    let input_path = dir.path().join("input.stl");
    let output_path = dir.path().join("output.3mf");
    let mesh = create_broken_tetrahedron_with_hole();
    write_stl(&input_path, &mesh).unwrap();

    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "stl23mf",
            "--",
            input_path.to_str().unwrap(),
            "--repair-only",
            "planar-holes,naked-edges",
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("Failed to execute CLI");

    if !output.status.success() {
        panic!(
            "CLI run failed!\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert!(output_path.exists());
}

#[test]
fn test_cli_clean_file_bypass_logging() {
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

    if !output.status.success() {
        panic!(
            "CLI run failed!\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout_str.contains("repair_skipped") || stdout_str.contains("defect_free"),
        "stdout: {}",
        stdout_str
    );
}
