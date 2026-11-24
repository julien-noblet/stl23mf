mod common;

use std::path::PathBuf;
use stl23mf::io::{read_3mf_from_file, read_stl_from_file, write_3mf_to_file};
use stl23mf::{Mesh, MeshHealth, RepairLevel, RepairPipeline};
use tempfile::tempdir;

#[test]
fn test_connected_collinear_faces_preserve_zero_open_edges() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 10.0, 0.0);

    mesh.add_triangle(v0, v1, v2);
    mesh.add_triangle(v0, v2, v3);

    let v_mid = mesh.add_vertex(5.0, 5.0, 0.0);
    mesh.add_triangle(v0, v_mid, v2);

    let initial_open = MeshHealth::analyze(&mesh).open_edges;

    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    let final_open = MeshHealth::analyze(&mesh).open_edges;
    assert_eq!(report.degenerate_faces_removed, 0);
    assert_eq!(report.internal_faces_removed, 0);
    assert_eq!(final_open, initial_open);
}

#[test]
fn test_synthetic_precision_block_collinear_slivers_watertight() {
    // Closed 10x10x10 cube whose top face contains a zero-area collinear sliver
    // (v4, v6, v_mid) connected cleanly into the watertight surface mesh.
    let mut mesh = common::make_cube_mesh([0.0, 0.0, 0.0], 10.0);
    // Remove original top triangles (indices 2 and 3)
    mesh.triangles.drain(2..4);
    // Vertices 4=(0,0,10), 5=(10,0,10), 6=(10,10,10), 7=(0,10,10)
    let v_mid = mesh.add_vertex(5.0, 5.0, 10.0);
    // Replace top face with conformal split + collinear sliver
    mesh.add_triangle(4, 5, 6);
    mesh.add_triangle(4, 6, v_mid); // zero-area collinear sliver along diagonal (4, 6)
    mesh.add_triangle(4, v_mid, 7);
    mesh.add_triangle(v_mid, 6, 7);

    let init_health = MeshHealth::analyze(&mesh);
    assert!(init_health.is_watertight);

    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    assert_eq!(report.degenerate_faces_removed, 0);
    assert_eq!(report.internal_faces_removed, 0);
    let post_health = MeshHealth::analyze(&mesh);
    assert!(post_health.is_watertight);
    assert_eq!(post_health.open_edges, 0);
    assert_eq!(post_health.non_manifold_edges, 0);

    let dir = tempdir().unwrap();
    let out_3mf = dir.path().join("synthetic-precision-block.3mf");
    write_3mf_to_file(&out_3mf, &mesh).expect("Write 3MF");
    common::assert_watertight_3mf(&out_3mf);
}

#[test]
fn test_synthetic_overhang_internal_ribs_removed() {
    // Closed 10x10x10 cube with an internal coplanar rib across its diagonal plane
    // subdivided around center point (5, 5, 5) into 4 coplanar triangles.
    let mut mesh = common::make_cube_mesh([0.0, 0.0, 0.0], 10.0);
    // Diagonal vertices: 0=(0,0,0), 2=(10,10,0), 6=(10,10,10), 4=(0,0,10)
    let center = mesh.add_vertex(5.0, 5.0, 5.0);
    mesh.add_triangle(0, 2, center);
    mesh.add_triangle(2, 6, center);
    mesh.add_triangle(6, 4, center);
    mesh.add_triangle(4, 0, center);

    assert_eq!(mesh.triangle_count(), 16);

    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    assert_eq!(report.internal_faces_removed, 4);
    assert_eq!(report.final_triangles, 12);
    assert_eq!(report.degenerate_faces_removed, 0);

    let dir = tempdir().unwrap();
    let out_3mf = dir.path().join("synthetic-overhang-test.3mf");
    write_3mf_to_file(&out_3mf, &mesh).expect("Write 3MF");
    let reloaded = common::assert_watertight_3mf(&out_3mf);
    assert_eq!(reloaded.triangle_count(), 12);
}

fn local_model_path(filename: &str) -> PathBuf {
    let dir = std::env::var("STL23MF_TEST_MODELS_DIR").expect(
        "STL23MF_TEST_MODELS_DIR must be set when running ignored local model regression tests",
    );
    let path = PathBuf::from(dir).join(filename);
    assert!(
        path.exists(),
        "Expected local regression model at {}",
        path.display()
    );
    path
}

#[test]
#[ignore = "Requires local regression model set via STL23MF_TEST_MODELS_DIR"]
fn test_precision_block_watertight_conversion() {
    let path = local_model_path("precision-block.stl");

    let mut mesh = read_stl_from_file(path).expect("Failed to read precision-block.stl");
    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    assert_eq!(report.degenerate_faces_removed, 0);
    assert_eq!(report.internal_faces_removed, 0);

    let health = MeshHealth::analyze(&mesh);
    assert_eq!(
        health.open_edges, 0,
        "Expected 0 open edges on precision-block after light repair"
    );
    assert_eq!(
        health.non_manifold_edges, 0,
        "Expected 0 non-manifold edges on precision-block after light repair"
    );

    let dir = tempdir().unwrap();
    let out_3mf = dir.path().join("precision-block.3mf");
    write_3mf_to_file(&out_3mf, &mesh).expect("Write 3MF");
    assert!(out_3mf.exists());

    let reloaded = read_3mf_from_file(&out_3mf).expect("Reload 3MF");
    let reloaded_health = MeshHealth::analyze(&reloaded);
    assert_eq!(reloaded_health.open_edges, 0);
    assert_eq!(reloaded_health.non_manifold_edges, 0);
}

#[test]
#[ignore = "Requires local regression model set via STL23MF_TEST_MODELS_DIR"]
fn test_overhang_test_internal_sheet_removal() {
    let path = local_model_path("overhang-test.stl");

    let mut mesh = read_stl_from_file(path).expect("Failed to read overhang-test.stl");
    assert_eq!(mesh.triangle_count(), 128);

    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    assert_eq!(report.internal_faces_removed, 18);
    assert_eq!(report.final_triangles, 110);
    assert_eq!(report.degenerate_faces_removed, 0);

    let health = MeshHealth::analyze(&mesh);
    assert_eq!(
        health.open_edges, 0,
        "Expected 0 open edges on overhang-test after internal sheet removal"
    );
    assert_eq!(
        health.non_manifold_edges, 0,
        "Expected 0 non-manifold edges on overhang-test after internal sheet removal"
    );

    let dir = tempdir().unwrap();
    let out_3mf = dir.path().join("overhang-test.3mf");
    write_3mf_to_file(&out_3mf, &mesh).expect("Write 3MF");
    assert!(out_3mf.exists());

    let reloaded = read_3mf_from_file(&out_3mf).expect("Reload 3MF");
    let reloaded_health = MeshHealth::analyze(&reloaded);
    assert_eq!(reloaded_health.open_edges, 0);
    assert_eq!(reloaded_health.non_manifold_edges, 0);
}
