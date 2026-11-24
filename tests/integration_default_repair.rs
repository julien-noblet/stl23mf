mod common;

use predicates::prelude::*;
use stl23mf::MeshHealth;
use stl23mf::io::read_3mf_from_file;
use tempfile::tempdir;

#[test]
fn test_default_repair_light_enabled() {
    let dir = tempdir().expect("Failed to create tempdir");
    let input_stl = dir.path().join("quad.stl");
    let output_default_3mf = dir.path().join("output_default.3mf");
    let output_none_3mf = dir.path().join("output_none.3mf");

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

    common::write_ascii_stl(&input_stl, stl_content);

    // Test 1: Run conversion with NO repair flags -> Default should be `light`
    common::stl23mf_cmd()
        .arg(&input_stl)
        .arg("-o")
        .arg(&output_default_3mf)
        .assert()
        .success()
        .stdout(predicate::str::contains("welded 2 vertices"));

    let mesh_repaired = read_3mf_from_file(&output_default_3mf).expect("Read default 3MF");
    assert_eq!(mesh_repaired.vertex_count(), 4);
    assert_eq!(mesh_repaired.triangle_count(), 2);
    assert_eq!(MeshHealth::analyze(&mesh_repaired).open_edges, 4);

    // Test 2: Run conversion with `--repair none` -> Opt-out should preserve 6 unshared vertices
    common::stl23mf_cmd()
        .arg(&input_stl)
        .arg("-o")
        .arg(&output_none_3mf)
        .arg("--repair")
        .arg("none")
        .assert()
        .success();

    let mesh_raw = read_3mf_from_file(&output_none_3mf).expect("Read none 3MF");
    assert_eq!(mesh_raw.vertex_count(), 6);
    assert_eq!(mesh_raw.triangle_count(), 2);
}
