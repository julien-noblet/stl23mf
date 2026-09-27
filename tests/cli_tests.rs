use std::fs::File;
use std::io::Write;
use std::process::Command;
use tempfile::tempdir;

fn create_synthetic_subdivided_plane_stl(path: &std::path::Path, n: usize) {
    let mut content = String::from("solid grid\n");
    for y in 0..n {
        for x in 0..n {
            let x0 = x as f32;
            let x1 = (x + 1) as f32;
            let y0 = y as f32;
            let y1 = (y + 1) as f32;

            // Triangle 1
            content.push_str(&format!(
                "facet normal 0 0 1\n  outer loop\n    vertex {} {} 0\n    vertex {} {} 0\n    vertex {} {} 0\n  endloop\nendfacet\n",
                x0, y0, x1, y0, x1, y1
            ));
            // Triangle 2
            content.push_str(&format!(
                "facet normal 0 0 1\n  outer loop\n    vertex {} {} 0\n    vertex {} {} 0\n    vertex {} {} 0\n  endloop\nendfacet\n",
                x0, y0, x1, y1, x0, y1
            ));
        }
    }
    content.push_str("endsolid grid\n");

    let mut f = File::create(path).expect("Failed to create synthetic STL");
    f.write_all(content.as_bytes()).unwrap();
}

#[test]
fn test_cli_simplify_default_preset() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid.stl");
    let threemf_path = dir.path().join("grid.3mf");

    create_synthetic_subdivided_plane_stl(&stl_path, 4);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--simplify")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    assert!(threemf_path.exists());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("simplified"));
}

#[test]
fn test_cli_simplify_specific_preset() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_high.stl");
    let threemf_path = dir.path().join("grid_high.3mf");

    create_synthetic_subdivided_plane_stl(&stl_path, 4);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--simplify")
        .arg("high")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    assert!(threemf_path.exists());
}

#[test]
fn test_cli_decimate() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_dec.stl");
    let threemf_path = dir.path().join("grid_dec.3mf");

    create_synthetic_subdivided_plane_stl(&stl_path, 6);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--decimate")
        .arg("50")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    assert!(threemf_path.exists());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("simplified"));
}

#[test]
fn test_cli_repair_max() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_max.stl");
    let threemf_path = dir.path().join("grid_max.3mf");

    // 18x18 quads -> 72 boundary edges > 64 hole capping threshold -> leaves residual defects
    create_synthetic_subdivided_plane_stl(&stl_path, 18);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--repair")
        .arg("max")
        .arg("--simplify")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    assert!(threemf_path.exists());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("simplified"));
}

#[test]
fn test_cli_repair_medium() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("grid_med.stl");
    let threemf_path = dir.path().join("grid_med.3mf");

    create_synthetic_subdivided_plane_stl(&stl_path, 4);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--repair")
        .arg("medium")
        .arg("--min-island-faces")
        .arg("4")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    assert!(threemf_path.exists());
}

#[test]
fn test_cli_auto_heal_and_final_status() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_auto.stl");
    let threemf_path = dir.path().join("grid_auto.3mf");

    create_synthetic_subdivided_plane_stl(&stl_path, 4);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--auto-heal")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    assert!(threemf_path.exists());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Status:"));
}

#[test]
fn test_cli_non_interactive_flag() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_non_inter.stl");
    let threemf_path = dir.path().join("grid_non_inter.3mf");

    // 18x18 grid has 72 boundary edges (> 64), so light repair won't cap it, leaving it non-manifold
    create_synthetic_subdivided_plane_stl(&stl_path, 18);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--non-interactive")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    assert!(threemf_path.exists());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Status: Non-manifold"));
}

#[test]
fn test_cli_verbosity_levels() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_v.stl");
    let threemf_path = dir.path().join("grid_v.3mf");

    create_synthetic_subdivided_plane_stl(&stl_path, 4);

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--non-interactive")
        .arg("-vv")
        .output()
        .expect("Failed to execute stl23mf CLI");

    assert!(output.status.success(), "CLI output: {:?}", output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Initial bounding box:"));
    assert!(stdout.contains("=== Final Mesh Topological Diagnostic ==="));
}
