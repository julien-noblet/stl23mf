use std::fs::File;
use std::io::Write;
use std::process::{Command, Stdio};
use tempfile::tempdir;

use stl23mf::io::read_3mf_from_file;

#[test]
fn test_default_repair_light_enabled() {
    let dir = tempdir().expect("Failed to create tempdir");
    let input_stl = dir.path().join("quad.stl");
    let output_default_3mf = dir.path().join("output_default.3mf");
    let output_none_3mf = dir.path().join("output_none.3mf");

    // 2 triangles sharing an edge, but with duplicated vertices (6 distinct vertices in raw STL)
    let stl_content = r#"solid quad
facet normal 0 0 1
  outer loop
    vertex 0 0 0
    vertex 10 0 0
    vertex 10 10 0
  endloop
endfacet
facet normal 0 0 1
  outer loop
    vertex 10 10 0
    vertex 0 10 0
    vertex 0 0 0
  endloop
endfacet
endsolid quad
"#;

    {
        let mut f = File::create(&input_stl).unwrap();
        f.write_all(stl_content.as_bytes()).unwrap();
    }

    let bin = env!("CARGO_BIN_EXE_stl23mf");

    // Test 1: Run conversion with NO repair flags -> Default should be `light`
    let status_default = Command::new(bin)
        .arg(&input_stl)
        .arg("-o")
        .arg(&output_default_3mf)
        .stdin(Stdio::null())
        .status()
        .expect("Failed to execute stl23mf");

    assert!(status_default.success());
    assert!(output_default_3mf.exists());

    let mesh_repaired = read_3mf_from_file(&output_default_3mf).expect("Read default 3MF");
    // Vertices should be welded from 6 down to 4 corners of the quad
    assert_eq!(mesh_repaired.vertex_count(), 4);
    assert_eq!(mesh_repaired.triangle_count(), 2);

    // Test 2: Run conversion with `--repair none` -> Opt-out should preserve 6 unshared vertices
    let status_none = Command::new(bin)
        .arg(&input_stl)
        .arg("-o")
        .arg(&output_none_3mf)
        .arg("--repair")
        .arg("none")
        .stdin(Stdio::null())
        .status()
        .expect("Failed to execute stl23mf with --repair none");

    assert!(status_none.success());
    assert!(output_none_3mf.exists());

    let mesh_raw = read_3mf_from_file(&output_none_3mf).expect("Read none 3MF");
    assert_eq!(mesh_raw.vertex_count(), 6);
    assert_eq!(mesh_raw.triangle_count(), 2);
}
