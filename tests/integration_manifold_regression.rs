use std::collections::HashMap;
use std::path::Path;
use stl23mf::io::{read_3mf_from_file, read_stl_from_file, write_3mf_to_file};
use stl23mf::{Mesh, RepairLevel, RepairPipeline};
use tempfile::tempdir;

fn count_open_edges(mesh: &Mesh) -> usize {
    let mut edge_counts: HashMap<(u32, u32), usize> = HashMap::new();
    for tri in &mesh.triangles {
        let edges = [
            (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
            (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
            (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
        ];
        for e in edges {
            *edge_counts.entry(e).or_insert(0) += 1;
        }
    }
    edge_counts.values().filter(|&&count| count == 1).count()
}

fn count_non_manifold_edges(mesh: &Mesh) -> usize {
    let mut edge_counts: HashMap<(u32, u32), usize> = HashMap::new();
    for tri in &mesh.triangles {
        let edges = [
            (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
            (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
            (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
        ];
        for e in edges {
            *edge_counts.entry(e).or_insert(0) += 1;
        }
    }
    edge_counts.values().filter(|&&count| count > 2).count()
}

#[test]
fn test_connected_collinear_faces_preserve_zero_open_edges() {
    let mut mesh = Mesh::new();
    // Two triangles sharing an edge (v0, v2)
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 10.0, 0.0);

    mesh.add_triangle(v0, v1, v2);
    mesh.add_triangle(v0, v2, v3);

    // Add a collinear sliver along the shared diagonal edge (v0, v2) with an intermediate point v_mid
    let v_mid = mesh.add_vertex(5.0, 5.0, 0.0);
    // Slivers connected along the line
    mesh.add_triangle(v0, v_mid, v2);

    let initial_open = count_open_edges(&mesh);

    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    let final_open = count_open_edges(&mesh);
    // Non-collapsed triangles must not be deleted to tear new open edges
    assert_eq!(report.degenerate_faces_removed, 0);
    assert_eq!(report.internal_faces_removed, 0);
    assert_eq!(final_open, initial_open);
}

#[test]
fn test_precision_block_watertight_conversion() {
    let path = Path::new("/home/julien/GoogleDrive/3D/Calib/Set/precision-block.stl");
    if !path.exists() {
        eprintln!(
            "Skipping precision-block test: file not found at {}",
            path.display()
        );
        return;
    }

    let mut mesh = read_stl_from_file(path).expect("Failed to read precision-block.stl");
    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    // After vertex welding, degenerate face removal must NOT delete connected collinear triangles
    assert_eq!(report.degenerate_faces_removed, 0);
    assert_eq!(report.internal_faces_removed, 0);

    // Open edges and non-manifold edges must be exactly 0
    let open_edges = count_open_edges(&mesh);
    assert_eq!(
        open_edges, 0,
        "Expected 0 open edges on precision-block after light repair"
    );
    let nm_edges = count_non_manifold_edges(&mesh);
    assert_eq!(
        nm_edges, 0,
        "Expected 0 non-manifold edges on precision-block after light repair"
    );

    // Write to 3MF and read back to confirm valid export
    let dir = tempdir().unwrap();
    let out_3mf = dir.path().join("precision-block.3mf");
    write_3mf_to_file(&out_3mf, &mesh).expect("Write 3MF");
    assert!(out_3mf.exists());

    let reloaded = read_3mf_from_file(&out_3mf).expect("Reload 3MF");
    assert_eq!(count_open_edges(&reloaded), 0);
    assert_eq!(count_non_manifold_edges(&reloaded), 0);
}

#[test]
fn test_overhang_test_internal_sheet_removal() {
    let path = Path::new("/home/julien/GoogleDrive/3D/Calib/Set/overhang-test.stl");
    if !path.exists() {
        eprintln!(
            "Skipping overhang-test: file not found at {}",
            path.display()
        );
        return;
    }

    let mut mesh = read_stl_from_file(path).expect("Failed to read overhang-test.stl");
    assert_eq!(mesh.triangle_count(), 128);

    let pipeline = RepairPipeline::new(RepairLevel::Light).with_weld_tolerance(1e-4);
    let report = pipeline.apply(&mut mesh);

    // Exactly 18 internal rib triangles removed
    assert_eq!(report.internal_faces_removed, 18);
    assert_eq!(report.final_triangles, 110);
    assert_eq!(report.degenerate_faces_removed, 0);

    // Open edges and non-manifold edges must be exactly 0
    let open_edges = count_open_edges(&mesh);
    assert_eq!(
        open_edges, 0,
        "Expected 0 open edges on overhang-test after internal sheet removal"
    );
    let nm_edges = count_non_manifold_edges(&mesh);
    assert_eq!(
        nm_edges, 0,
        "Expected 0 non-manifold edges on overhang-test after internal sheet removal"
    );

    // Write to 3MF and read back to confirm valid export
    let dir = tempdir().unwrap();
    let out_3mf = dir.path().join("overhang-test.3mf");
    write_3mf_to_file(&out_3mf, &mesh).expect("Write 3MF");
    assert!(out_3mf.exists());

    let reloaded = read_3mf_from_file(&out_3mf).expect("Reload 3MF");
    assert_eq!(count_open_edges(&reloaded), 0);
    assert_eq!(count_non_manifold_edges(&reloaded), 0);
}
