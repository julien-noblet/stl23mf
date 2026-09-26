use std::fs::File;
use std::io::Write;
use tempfile::tempdir;

use stl23mf::io::{read_3mf_from_file, read_stl_from_file, write_3mf_to_file};
use stl23mf::{RepairLevel, RepairPipeline};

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
