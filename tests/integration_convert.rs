use std::fs::File;
use std::io::{Read, Write};
use tempfile::tempdir;
use zip::ZipArchive;

use stl23mf::io::{read_stl_from_file, write_3mf_to_file};

#[test]
fn test_end_to_end_stl_to_3mf_conversion() {
    let dir = tempdir().expect("Failed to create tempdir");
    let stl_path = dir.path().join("pyramid.stl");
    let threemf_path = dir.path().join("pyramid.3mf");

    // Create an ASCII STL pyramid
    let ascii_content = r#"solid pyramid
facet normal 0.0 -1.0 0.0
  outer loop
    vertex 0.0 0.0 0.0
    vertex 10.0 0.0 0.0
    vertex 5.0 0.0 10.0
  endloop
endfacet
facet normal 0.0 0.0 1.0
  outer loop
    vertex 0.0 0.0 0.0
    vertex 5.0 0.0 10.0
    vertex 5.0 10.0 5.0
  endloop
endfacet
endsolid pyramid
"#;

    {
        let mut f = File::create(&stl_path).expect("Failed to write STL");
        f.write_all(ascii_content.as_bytes()).unwrap();
    }

    // 1. Read STL
    let mesh = read_stl_from_file(&stl_path).expect("Failed to read STL");
    assert_eq!(mesh.triangle_count(), 2);
    assert_eq!(mesh.vertex_count(), 6);

    // 2. Export 3MF
    write_3mf_to_file(&threemf_path, &mesh).expect("Failed to write 3MF");
    assert!(threemf_path.exists());

    // 3. Inspect generated 3MF archive
    let threemf_file = File::open(&threemf_path).expect("Failed to open 3MF");
    let mut zip = ZipArchive::new(threemf_file).expect("3MF is not a valid zip archive");

    assert!(zip.by_name("[Content_Types].xml").is_ok());
    assert!(zip.by_name("_rels/.rels").is_ok());

    let mut model_entry = zip.by_name("3D/3dmodel.model").expect("Missing model XML");
    let mut model_xml = String::new();
    model_entry.read_to_string(&mut model_xml).unwrap();

    assert!(model_xml.contains(r#"<model unit="millimeter""#));
    assert!(model_xml.contains(r#"<vertex x="0" y="0" z="0"/>"#));
    assert!(model_xml.contains(r#"<vertex x="10" y="0" z="0"/>"#));
    assert!(model_xml.contains(r#"<vertex x="5" y="0" z="10"/>"#));
    assert!(model_xml.contains(r#"<triangle v1="0" v2="1" v3="2"/>"#));
    assert!(model_xml.contains(r#"<triangle v1="3" v2="4" v3="5"/>"#));
}
