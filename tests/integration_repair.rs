use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

use stl23mf::io::{read_3mf_from_file, read_stl_from_file, write_3mf_to_file};
use stl23mf::{RepairLevel, RepairPipeline};

mod common;

#[test]
fn test_end_to_end_repair_pipeline() {
    let dir = tempdir().expect("Failed to create tempdir");
    let input_stl = dir.path().join("flawed_mesh.stl");
    let output_3mf = dir.path().join("repaired_mesh.3mf");

    // Flawed STL:
    // Facet 1: (0,0,0) -> (10,0,0) -> (10,10,0)
    // Facet 2: Duplicate coordinates but inverted winding: (10,10,0) -> (0,0,0) -> (0,10,0)
    // Facet 3: Collapsed degenerate triangle: (0,0,0) -> (0,0,0) -> (10,0,0)
    let flawed_stl_content = r#"solid flawed
facet normal 0 0 1
  outer loop
    vertex 0 0 0
    vertex 10 0 0
    vertex 10 10 0
  endloop
endfacet
facet normal 0 0 -1
  outer loop
    vertex 10 10 0
    vertex 0 0 0
    vertex 0 10 0
  endloop
endfacet
facet normal 0 0 0
  outer loop
    vertex 0 0 0
    vertex 0 0 0
    vertex 10 0 0
  endloop
endfacet
endsolid flawed
"#;

    {
        let mut f = File::create(&input_stl).unwrap();
        f.write_all(flawed_stl_content.as_bytes()).unwrap();
    }

    // 1. Read the raw flawed STL
    let mut mesh = read_stl_from_file(&input_stl).expect("Read flawed STL");
    assert_eq!(mesh.vertex_count(), 9); // Unindexed: 3 vertices * 3 facets
    assert_eq!(mesh.triangle_count(), 3);

    // 2. Execute Repair Pipeline (Light level)
    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    // Initial 9 vertices:
    // Facet 1 has (0,0,0), (10,0,0), (10,10,0).
    // Facet 2 has (10,10,0) [coincident], (0,0,0) [coincident], (0,10,0) [new].
    // Facet 3 has (0,0,0) [coincident], (0,0,0) [coincident], (10,0,0) [coincident].
    // In total, 5 coincident vertices are welded.
    // Facet 3 collapses and is removed.
    // The remaining vertices are the 4 corners of the quad.
    assert_eq!(report.final_vertices, 4);
    assert_eq!(report.final_triangles, 2);
    assert_eq!(report.degenerate_faces_removed, 1);
    assert_eq!(report.normals_flipped, 1);

    // 3. Export repaired mesh to 3MF
    write_3mf_to_file(&output_3mf, &mesh).expect("Write repaired 3MF");
    assert!(output_3mf.exists());

    // 4. Verify output 3MF geometry
    let reloaded = read_3mf_from_file(&output_3mf).expect("Read back repaired 3MF");
    assert_eq!(reloaded.vertex_count(), 4);
    assert_eq!(reloaded.triangle_count(), 2);
}

#[test]
fn test_end_to_end_composite_repair_and_export() {
    let dir = tempdir().expect("Failed to create tempdir");
    let output_3mf = dir.path().join("repaired_composite.3mf");

    let mut mesh = stl23mf::Mesh::new();
    // Create vertices for unit cube
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
    let v4 = mesh.add_vertex(0.0, 0.0, 10.0);
    let v5 = mesh.add_vertex(10.0, 0.0, 10.0);
    let v6 = mesh.add_vertex(10.0, 10.0, 10.0);
    let v7 = mesh.add_vertex(0.0, 10.0, 10.0);

    // 5 faces of cube with inverted winding (missing top face: hole)
    mesh.add_triangle(v0, v1, v2); // inverted bottom
    mesh.add_triangle(v0, v2, v3);
    mesh.add_triangle(v0, v5, v1); // inverted front
    mesh.add_triangle(v0, v4, v5);
    mesh.add_triangle(v3, v2, v6); // inverted back
    mesh.add_triangle(v3, v6, v7);
    mesh.add_triangle(v0, v7, v4); // inverted left
    mesh.add_triangle(v0, v3, v7);
    mesh.add_triangle(v1, v6, v2); // inverted right
    mesh.add_triangle(v1, v5, v6);

    // Add identical duplicate of first triangle
    mesh.add_triangle(v1, v2, v0);

    // Add opposing pair (internal phantom face)
    mesh.add_triangle(v0, v6, v2);
    mesh.add_triangle(v0, v2, v6);

    // Add degenerate collapsed triangle
    mesh.add_triangle(v0, v0, v1);

    assert_eq!(mesh.triangle_count(), 14);

    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    assert_eq!(report.degenerate_faces_removed, 1);
    assert_eq!(report.duplicate_faces_removed, 3); // 1 duplicate + 2 opposing
    assert_eq!(report.holes_capped, 1); // Capped top face (+2 triangles)
    assert_eq!(report.final_triangles, 12);
    assert!(
        report.normals_flipped > 0,
        "Inverted shell must be flipped outward"
    );

    // Write to 3MF and read back
    write_3mf_to_file(&output_3mf, &mesh).expect("Write 3MF");
    assert!(output_3mf.exists());

    let reloaded = read_3mf_from_file(&output_3mf).expect("Reload 3MF");
    assert_eq!(reloaded.vertex_count(), 8);
    assert_eq!(reloaded.triangle_count(), 12);
}

#[test]
fn test_ultra_cascade_avoids_voxelization_when_max_repairs() {
    let mut mesh = stl23mf::Mesh::new();
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
    let v4 = mesh.add_vertex(0.0, 0.0, 10.0);
    let v5 = mesh.add_vertex(10.0, 0.0, 10.0);
    let v6 = mesh.add_vertex(10.0, 10.0, 10.0);
    let v7 = mesh.add_vertex(0.0, 10.0, 10.0);

    // 5 faces of a cube (missing top face)
    mesh.add_triangle(v0, v2, v1);
    mesh.add_triangle(v0, v3, v2);
    mesh.add_triangle(v0, v1, v5);
    mesh.add_triangle(v0, v5, v4);
    mesh.add_triangle(v3, v6, v2);
    mesh.add_triangle(v3, v7, v6);
    mesh.add_triangle(v0, v4, v7);
    mesh.add_triangle(v0, v7, v3);
    mesh.add_triangle(v1, v2, v6);
    mesh.add_triangle(v1, v6, v5);

    let pipeline = RepairPipeline::new(RepairLevel::Ultra);
    let report = pipeline.apply(&mut mesh);

    // Ultra cascades to max first; since max caps the hole to create a watertight cube (12 triangles),
    // it skips voxel remeshing and preserves the clean 12-triangle geometry.
    assert_eq!(report.final_triangles, 12);
    assert_eq!(report.final_vertices, 8);
    let health = stl23mf::MeshHealth::analyze(&mesh);
    assert!(health.is_watertight);
}

#[test]
fn test_candidate_tracking_strictly_better_comparison() {
    let mut good_mesh = stl23mf::Mesh::new();
    let v0 = good_mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = good_mesh.add_vertex(10.0, 0.0, 0.0);
    let v2 = good_mesh.add_vertex(10.0, 10.0, 0.0);
    good_mesh.add_triangle(v0, v1, v2);

    let health1 = stl23mf::MeshHealth::analyze(&good_mesh);
    let health2 = health1.clone();

    // With identical health, lower tier rank should NOT be replaced by higher tier rank
    assert!(!health2.is_strictly_better(
        &health1,
        RepairLevel::Extra.rank(),
        RepairLevel::Max.rank()
    ));
    // Lower tier rank IS strictly better than higher tier rank when scores tie
    assert!(health1.is_strictly_better(
        &health2,
        RepairLevel::Max.rank(),
        RepairLevel::Extra.rank()
    ));
}

#[test]
fn test_binary_stl_extra_repair_gap_stitching_and_thumbnail() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("gap_quads.stl");
    let out_3mf = dir.path().join("gap_quads.3mf");

    let triangles = vec![
        ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]),
        ([0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]),
        ([1.02, 0.0, 0.0], [2.02, 0.0, 0.0], [2.02, 1.0, 0.0]),
        ([1.02, 0.0, 0.0], [2.02, 1.0, 0.0], [1.02, 1.0, 0.0]),
    ];
    common::write_binary_stl(&stl_path, &triangles);

    let mut mesh = read_stl_from_file(&stl_path).unwrap();
    let report = RepairPipeline::new(RepairLevel::Extra).apply(&mut mesh);
    assert!(report.holes_capped > 0);
    assert_eq!(mesh.triangle_count(), 6);
    let health = stl23mf::MeshHealth::analyze(&mesh);
    assert_eq!(health.non_manifold_edges, 0);

    let thumb = stl23mf::generate_thumbnail(&mesh, &stl23mf::ThumbnailOptions::default()).unwrap();
    stl23mf::io::write_3mf_to_file_with_thumbnail(&out_3mf, &mesh, Some(&thumb)).unwrap();

    let (reloaded, reloaded_thumb, _) = common::read_3mf_with_thumb_and_health(&out_3mf);
    assert_eq!(reloaded.triangle_count(), 6);
    let png_bytes = reloaded_thumb.unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size()];
    reader.next_frame(&mut buf).unwrap();
}

#[test]
fn test_binary_stl_ultra_voxel_remesh_watertight_3mf() {
    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("fin_cube.stl");
    let out_3mf = dir.path().join("fin_cube_ultra.3mf");

    common::write_non_manifold_voxel_target_stl(&stl_path);
    let mut mesh = read_stl_from_file(&stl_path).unwrap();
    assert_eq!(mesh.triangle_count(), 13);

    let report = RepairPipeline::new(RepairLevel::Ultra).apply(&mut mesh);
    assert!(report.final_triangles > 100);
    assert!(stl23mf::MeshHealth::analyze(&mesh).is_watertight);

    write_3mf_to_file(&out_3mf, &mesh).unwrap();
    let reloaded = common::assert_watertight_3mf(&out_3mf);
    assert!(reloaded.triangle_count() > 100);
}

#[test]
fn test_3mf_assembly_repair_and_simplify_pipeline() {
    let dir = tempdir().unwrap();
    let in_3mf = dir.path().join("assembly.3mf");
    let out_3mf = dir.path().join("assembly_repaired.3mf");

    common::write_3mf_assembly(&in_3mf);
    let mut mesh = stl23mf::io::load_mesh(&in_3mf).unwrap();
    assert_eq!(mesh.triangle_count(), 24);

    let pipeline = RepairPipeline::new(RepairLevel::Max)
        .with_planar_simplification(true, 0.5)
        .with_simplify_options(stl23mf::SimplifyOptions::with_preset(
            stl23mf::SimplifyPreset::ExtraHigh,
        ));
    let _ = pipeline.apply(&mut mesh);
    write_3mf_to_file(&out_3mf, &mesh).unwrap();

    let reloaded = common::assert_watertight_3mf(&out_3mf);
    let (min, max) = reloaded.bounding_box().unwrap();
    assert!((min[0] - 0.0).abs() < 1e-4);
    assert!((min[1] - 5.0).abs() < 1e-4);
    assert!((min[2] - 0.0).abs() < 1e-4);
    assert!((max[0] - 30.0).abs() < 1e-4);
    assert!((max[1] - 15.0).abs() < 1e-4);
    assert!((max[2] - 10.0).abs() < 1e-4);
}
