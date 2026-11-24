mod common;

use predicates::prelude::*;
use stl23mf::Mesh;
use stl23mf::io::read_3mf_from_file;
use tempfile::tempdir;

#[test]
fn test_cli_simplify_default_preset() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid.stl");
    let threemf_path = dir.path().join("grid.3mf");

    common::write_subdivided_plane_stl(&stl_path, 4);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--simplify")
        .assert()
        .success()
        .stdout(predicate::str::contains("simplified"));

    let (mesh, _) = common::read_3mf_and_health(&threemf_path);
    assert!(mesh.triangle_count() < 32);
}

#[test]
fn test_cli_simplify_specific_preset() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_high.stl");
    let threemf_path = dir.path().join("grid_high.3mf");

    common::write_subdivided_plane_stl(&stl_path, 4);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--simplify")
        .arg("high")
        .assert()
        .success()
        .stdout(predicate::str::contains("simplified"));

    let (mesh, _) = common::read_3mf_and_health(&threemf_path);
    assert!(mesh.triangle_count() < 32);
}

#[test]
fn test_cli_decimate() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_dec.stl");
    let threemf_path = dir.path().join("grid_dec.3mf");

    common::write_subdivided_plane_stl(&stl_path, 6);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--decimate")
        .arg("50")
        .assert()
        .success()
        .stdout(predicate::str::contains("simplified"));

    let (mesh, _) = common::read_3mf_and_health(&threemf_path);
    assert!(mesh.triangle_count() < 72);
}

#[test]
fn test_cli_repair_max() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_max.stl");
    let threemf_path = dir.path().join("grid_max.3mf");

    common::write_subdivided_plane_stl(&stl_path, 18);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--repair")
        .arg("max")
        .arg("--simplify")
        .assert()
        .success()
        .stdout(predicate::str::contains("simplified"));

    let (mesh, _) = common::read_3mf_and_health(&threemf_path);
    assert!(mesh.triangle_count() < 648);
}

#[test]
fn test_cli_repair_medium() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("island_med.stl");
    let threemf_path = dir.path().join("island_med.3mf");

    common::write_cube_with_island_stl(&stl_path);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--repair")
        .arg("medium")
        .arg("--min-island-faces")
        .arg("4")
        .assert()
        .success()
        .stdout(predicate::str::contains("Status: Manifold"));

    let mesh = common::assert_watertight_3mf(&threemf_path);
    assert_eq!(mesh.triangle_count(), 12);
}

#[test]
fn test_cli_auto_heal_and_final_status() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("island_auto.stl");
    let threemf_path = dir.path().join("island_auto.3mf");

    common::write_cube_with_island_stl(&stl_path);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--auto-heal")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Escalating repair level to 'medium'")
                .and(predicate::str::contains("Status: Manifold")),
        );

    let mesh = common::assert_watertight_3mf(&threemf_path);
    assert_eq!(mesh.triangle_count(), 12);
}

#[test]
fn test_cli_non_interactive_flag() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_non_inter.stl");
    let threemf_path = dir.path().join("grid_non_inter.3mf");

    common::write_subdivided_plane_stl(&stl_path, 18);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--non-interactive")
        .assert()
        .success()
        .stdout(predicate::str::contains("Status: Non-manifold"))
        .stderr(predicate::str::contains("Tip: Mesh remains non-manifold"));

    let (mesh, health) = common::read_3mf_and_health(&threemf_path);
    assert!(!health.is_watertight);
    assert_eq!(mesh.triangle_count(), 648);
}

#[test]
fn test_cli_verbosity_levels_and_help_version() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_v.stl");
    let threemf_path = dir.path().join("grid_v.3mf");

    common::write_subdivided_plane_stl(&stl_path, 4);

    // -v
    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--non-interactive")
        .arg("-v")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Applying initial mesh repair").and(predicate::str::contains(
                "=== Final Mesh Topological Diagnostic ===",
            )),
        );

    // -vv
    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--non-interactive")
        .arg("-vv")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Initial bounding box:").and(predicate::str::contains(
                "=== Final Mesh Topological Diagnostic ===",
            )),
        );

    // -vvv
    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--non-interactive")
        .arg("-vvv")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "=== Final Mesh Topological Diagnostic ===",
        ));

    common::stl23mf_cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage: stl23mf"));

    common::stl23mf_cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("stl23mf"));
}

#[test]
fn test_cli_progress_flag() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_prog.stl");
    let threemf_path = dir.path().join("grid_prog.3mf");

    common::write_subdivided_plane_stl(&stl_path, 4);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--progress")
        .arg("--non-interactive")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Operation completed successfully.")
                .and(predicate::str::contains("\x1B[?25l").not()),
        );

    assert!(threemf_path.exists());
}

#[test]
fn test_cli_progression_alias_flag() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_prog_alias.stl");
    let threemf_path = dir.path().join("grid_prog_alias.3mf");

    common::write_subdivided_plane_stl(&stl_path, 4);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--progression")
        .arg("--non-interactive")
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "Operation completed successfully.",
        ));

    assert!(threemf_path.exists());
}

#[test]
fn test_cli_progress_batch_directory() {
    let dir = tempdir().expect("Failed to create tempdir");
    let in_dir = dir.path().join("inputs");
    let out_dir = dir.path().join("outputs");
    std::fs::create_dir_all(&in_dir).unwrap();

    let stl_path = in_dir.join("model.stl");
    common::write_subdivided_plane_stl(&stl_path, 2);

    common::stl23mf_cmd()
        .arg(&in_dir)
        .arg("-o")
        .arg(&out_dir)
        .arg("--progress")
        .arg("--non-interactive")
        .assert()
        .success()
        .stdout(predicate::str::contains("Summary: 1 files scanned"));

    assert!(out_dir.join("model.3mf").exists());
}

#[test]
fn test_cli_auto_heal_escalation_rollback() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("fin_rollback.stl");
    let threemf_path = dir.path().join("fin_rollback.3mf");

    common::write_cube_with_fin_stl(&stl_path);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--auto-heal")
        .assert()
        .success()
        .stdout(predicate::str::contains("Rolling back to"))
        .stderr(predicate::str::contains("Tip: Mesh remains non-manifold"));

    let (mesh, health) = common::read_3mf_and_health(&threemf_path);
    assert!(!health.is_watertight);
    assert_eq!(mesh.triangle_count(), 13);
}

#[test]
fn test_cli_simplify_planar_with_progress_and_repair_max() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("grid_planar.stl");
    let threemf_path = dir.path().join("grid_planar.3mf");

    common::write_subdivided_plane_stl(&stl_path, 18);

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--simplify-planar")
        .arg("--planar-angle")
        .arg("0.5")
        .arg("--repair")
        .arg("max")
        .arg("--progress")
        .arg("--non-interactive")
        .assert()
        .success()
        .stdout(predicate::str::contains("planar simplified"));

    let mesh_repaired = read_3mf_from_file(&threemf_path).expect("Read 3MF");
    assert_eq!(mesh_repaired.triangle_count(), 70);
    assert_eq!(mesh_repaired.vertex_count(), 72);
}

#[test]
fn test_cli_empty_mesh_bypasses_escalation() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("empty.stl");
    let threemf_path = dir.path().join("empty.3mf");

    common::write_ascii_stl(&stl_path, "solid empty\nendsolid empty\n");

    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("-o")
        .arg(&threemf_path)
        .arg("--auto-heal")
        .assert()
        .success()
        .stdout(
            predicate::str::contains("Loaded mesh: 0 vertices, 0 triangles")
                .and(predicate::str::contains("Rolling back").not())
                .and(predicate::str::contains("18446744073709551615").not())
                .and(predicate::str::contains("Escalating repair level").not()),
        );

    assert!(threemf_path.exists());
}

#[test]
fn test_cli_error_cases_return_nonzero_exit_code() {
    let dir = tempdir().unwrap();
    let missing = dir.path().join("missing.stl");

    common::stl23mf_cmd()
        .arg(&missing)
        .assert()
        .failure()
        .stderr(predicate::str::contains("Input file not found"));

    let valid = dir.path().join("cube.stl");
    common::write_cube_stl(&valid);

    common::stl23mf_cmd()
        .arg(&valid)
        .args(["--repair", "bogus"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Unknown repair level"));

    common::stl23mf_cmd()
        .arg(&valid)
        .args(["--simplify", "bogus"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Unknown simplify preset"));

    common::stl23mf_cmd()
        .arg(&valid)
        .args(["--auto-heal", "--non-interactive"])
        .assert()
        .failure();

    common::stl23mf_cmd()
        .arg(&valid)
        .args(["--no-thumbnail", "--regenerate-thumbnail"])
        .assert()
        .failure();

    // Truncated binary STL
    let bad_stl = dir.path().join("truncated.stl");
    let mut bad_bytes = vec![0u8; 80];
    bad_bytes.extend_from_slice(&10u32.to_le_bytes());
    std::fs::write(&bad_stl, bad_bytes).unwrap();
    common::stl23mf_cmd()
        .arg(&bad_stl)
        .arg("--non-interactive")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error:"));

    // Corrupt 3MF
    let bad_3mf = dir.path().join("corrupt.3mf");
    std::fs::write(&bad_3mf, b"not a zip").unwrap();
    common::stl23mf_cmd()
        .arg(&bad_3mf)
        .arg("--non-interactive")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Error:"));
}

#[test]
fn test_cli_default_output_path_and_3mf_assembly_input() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("part.stl");
    common::write_cube_stl(&stl_path);

    // Omit -o -> defaults to dir/part.3mf
    common::stl23mf_cmd()
        .arg(&stl_path)
        .arg("--non-interactive")
        .assert()
        .success();

    let expected_out = dir.path().join("part.3mf");
    assert!(expected_out.exists());
    let mesh = common::assert_watertight_3mf(&expected_out);
    assert_eq!(mesh.triangle_count(), 12);

    // 3MF component assembly input
    let asm_in = dir.path().join("asm_in.3mf");
    let asm_out = dir.path().join("asm_out.3mf");
    common::write_3mf_assembly(&asm_in);

    common::stl23mf_cmd()
        .arg(&asm_in)
        .arg("-o")
        .arg(&asm_out)
        .arg("--non-interactive")
        .assert()
        .success();

    let asm_mesh = common::assert_watertight_3mf(&asm_out);
    assert_eq!(asm_mesh.triangle_count(), 24);
    let (min, max) = asm_mesh.bounding_box().unwrap();
    assert!((min[1] - 5.0).abs() < 1e-4);
    assert!((max[0] - 30.0).abs() < 1e-4);
}

#[test]
fn test_cli_repair_extra_and_ultra_e2e() {
    let dir = tempdir().unwrap();

    // 1. --repair extra stitches 0.02 gap
    let gap_stl = dir.path().join("gap.stl");
    let gap_3mf = dir.path().join("gap_extra.3mf");
    common::write_binary_stl(
        &gap_stl,
        &[
            ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
            ([0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]),
            ([1.02, 0.0, 0.0], [2.02, 0.0, 0.0], [2.02, 1.0, 0.0]),
            ([1.02, 0.0, 0.0], [2.02, 1.0, 0.0], [1.02, 1.0, 0.0]),
        ],
    );
    common::stl23mf_cmd()
        .arg(&gap_stl)
        .arg("-o")
        .arg(&gap_3mf)
        .args(["--repair", "extra", "--non-interactive"])
        .assert()
        .success();
    let (gap_mesh, gap_health) = common::read_3mf_and_health(&gap_3mf);
    assert_eq!(gap_mesh.triangle_count(), 6);
    assert_eq!(gap_health.non_manifold_edges, 0);

    // 2. --repair ultra on non-manifold 3D voxel target -> watertight, no Ultra tip on stderr
    let nm_stl = dir.path().join("nm_bar.stl");
    let nm_3mf = dir.path().join("nm_bar_ultra.3mf");
    common::write_non_manifold_voxel_target_stl(&nm_stl);
    common::stl23mf_cmd()
        .arg(&nm_stl)
        .arg("-o")
        .arg(&nm_3mf)
        .args(["--repair", "ultra", "--non-interactive"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Status: Manifold"))
        .stderr(predicate::str::contains("Tip: Mesh remains non-manifold").not());
    common::assert_watertight_3mf(&nm_3mf);

    // 3. --repair ultra on flat 2D plane -> rolls back safely without panic
    let flat_stl = dir.path().join("flat18.stl");
    let flat_3mf = dir.path().join("flat18_ultra.3mf");
    common::write_subdivided_plane_stl(&flat_stl, 18);
    common::stl23mf_cmd()
        .arg(&flat_stl)
        .arg("-o")
        .arg(&flat_3mf)
        .args(["--repair", "ultra", "--non-interactive"])
        .assert()
        .success();
    let (flat_mesh, _) = common::read_3mf_and_health(&flat_3mf);
    assert_eq!(flat_mesh.triangle_count(), 648);
}

#[test]
fn test_cli_weld_tolerance_planar_angle_and_repair_none_simplify() {
    let dir = tempdir().unwrap();

    // Weld tolerance sensitivity (0.05 separation between two triangles)
    let split_stl = dir.path().join("split.stl");
    let out_tight = dir.path().join("tight.3mf");
    let out_loose = dir.path().join("loose.3mf");
    common::write_binary_stl(
        &split_stl,
        &[
            ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
            ([0.05, 0.0, 0.0], [1.05, 1.0, 0.0], [0.0, 1.0, 0.0]),
        ],
    );
    common::stl23mf_cmd()
        .arg(&split_stl)
        .arg("-o")
        .arg(&out_tight)
        .args(["--weld-tolerance", "1e-6", "--non-interactive"])
        .assert()
        .success();
    assert_eq!(read_3mf_from_file(&out_tight).unwrap().vertex_count(), 6);

    common::stl23mf_cmd()
        .arg(&split_stl)
        .arg("-o")
        .arg(&out_loose)
        .args(["--weld-tolerance", "0.1", "--non-interactive"])
        .assert()
        .success();
    assert_eq!(read_3mf_from_file(&out_loose).unwrap().vertex_count(), 4);

    // Planar angle sensitivity on 4x4 grid with slight Z bend (~1.14 deg) in one half
    let bent_3mf = dir.path().join("bent.3mf");
    let out_strict = dir.path().join("strict_angle.3mf");
    let out_tolerant = dir.path().join("tolerant_angle.3mf");
    let mut mesh = Mesh::new();
    let mut grid = vec![vec![0u32; 5]; 5];
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            let z = if x > 2 { (x as f32 - 2.0) * 0.02 } else { 0.0 };
            *cell = mesh.add_vertex(x as f32, y as f32, z);
        }
    }
    for y in 0..4 {
        for x in 0..4 {
            mesh.add_triangle(grid[y][x], grid[y][x + 1], grid[y + 1][x + 1]);
            mesh.add_triangle(grid[y][x], grid[y + 1][x + 1], grid[y + 1][x]);
        }
    }
    stl23mf::io::write_3mf_to_file(&bent_3mf, &mesh).unwrap();

    common::stl23mf_cmd()
        .arg(&bent_3mf)
        .arg("-o")
        .arg(&out_strict)
        .args([
            "--repair",
            "none",
            "--simplify-planar",
            "--planar-angle",
            "0.1",
            "--non-interactive",
        ])
        .assert()
        .success();
    common::stl23mf_cmd()
        .arg(&bent_3mf)
        .arg("-o")
        .arg(&out_tolerant)
        .args([
            "--repair",
            "none",
            "--simplify-planar",
            "--planar-angle",
            "2.0",
            "--non-interactive",
        ])
        .assert()
        .success();
    let m_strict = read_3mf_from_file(&out_strict).unwrap();
    let m_tolerant = read_3mf_from_file(&out_tolerant).unwrap();
    assert_eq!(m_strict.triangle_count(), 20);
    assert_eq!(m_tolerant.triangle_count(), 14);

    // --repair none + --simplify and --repair none + --simplify-planar
    let plane_stl = dir.path().join("plane4.stl");
    let out_none_qem = dir.path().join("none_qem.3mf");
    let out_none_planar = dir.path().join("none_planar.3mf");
    common::write_subdivided_plane_stl(&plane_stl, 4);

    common::stl23mf_cmd()
        .arg(&plane_stl)
        .arg("-o")
        .arg(&out_none_qem)
        .args(["--repair", "none", "--simplify", "--non-interactive"])
        .assert()
        .success();
    assert!(read_3mf_from_file(&out_none_qem).unwrap().triangle_count() < 32);

    // Note: planar clustering requires shared vertex indices, so use a 3MF input with shared vertices
    let plane_3mf = dir.path().join("plane4_shared.3mf");
    common::stl23mf_cmd()
        .arg(&plane_stl)
        .arg("-o")
        .arg(&plane_3mf)
        .args(["--non-interactive"])
        .assert()
        .success();
    common::stl23mf_cmd()
        .arg(&plane_3mf)
        .arg("-o")
        .arg(&out_none_planar)
        .args(["--repair", "none", "--simplify-planar", "--non-interactive"])
        .assert()
        .success();
    assert!(
        read_3mf_from_file(&out_none_planar)
            .unwrap()
            .triangle_count()
            < 32
    );
}
