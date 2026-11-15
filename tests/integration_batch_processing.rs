use std::fs::{File, create_dir_all};
use std::io::Write;
use std::process::Command;
use tempfile::tempdir;

use stl23mf::Mesh;
use stl23mf::io::{read_3mf_from_file, write_3mf_to_file};

fn create_sample_stl(path: &std::path::Path) {
    let content = r#"solid triangle
facet normal 0 0 1
  outer loop
    vertex 0 0 0
    vertex 1 0 0
    vertex 0 1 0
  endloop
endfacet
endsolid triangle
"#;
    let mut f = File::create(path).unwrap();
    f.write_all(content.as_bytes()).unwrap();
}

fn create_sample_3mf(path: &std::path::Path) {
    let mut mesh = Mesh::new();
    let v1 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(10.0, 0.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
    mesh.add_triangle(v1, v2, v3);
    write_3mf_to_file(path, &mesh).unwrap();
}

#[test]
fn test_batch_processing_with_output_directory() {
    let in_dir = tempdir().expect("Failed to create in_dir");
    let out_dir = tempdir().expect("Failed to create out_dir");

    let sub_in = in_dir.path().join("sub/nested");
    create_dir_all(&sub_in).unwrap();

    let file_stl = in_dir.path().join("part.stl");
    let file_3mf = sub_in.join("model.3mf");
    let file_txt = sub_in.join("license.txt");

    create_sample_stl(&file_stl);
    create_sample_3mf(&file_3mf);
    File::create(&file_txt)
        .unwrap()
        .write_all(b"MIT License")
        .unwrap();

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .output()
        .expect("Failed to execute stl23mf");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("File"));
    assert!(stdout.contains("part.stl"));
    assert!(stdout.contains("model.3mf"));
    assert!(stdout.contains("license.txt"));
    assert!(stdout.contains("Summary:"));

    // Verify converted and copied files
    let expected_stl_out = out_dir.path().join("part.3mf");
    let expected_3mf_out = out_dir.path().join("sub/nested/model.3mf");
    let expected_txt_out = out_dir.path().join("sub/nested/license.txt");

    assert!(expected_stl_out.exists());
    assert!(expected_3mf_out.exists());
    assert!(expected_txt_out.exists());

    let copied_txt = std::fs::read(&expected_txt_out).unwrap();
    assert_eq!(copied_txt, b"MIT License");

    let mesh_converted = read_3mf_from_file(&expected_stl_out).unwrap();
    assert_eq!(mesh_converted.triangle_count(), 1);
}

#[test]
fn test_batch_processing_in_place() {
    let in_dir = tempdir().expect("Failed to create in_dir");

    let file_stl = in_dir.path().join("widget.stl");
    let file_doc = in_dir.path().join("manual.doc");

    create_sample_stl(&file_stl);
    File::create(&file_doc)
        .unwrap()
        .write_all(b"User manual")
        .unwrap();

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(in_dir.path())
        .output()
        .expect("Failed to execute stl23mf");

    assert!(output.status.success());

    // STL converted to .3mf in-place
    let generated_3mf = in_dir.path().join("widget.3mf");
    assert!(generated_3mf.exists());

    // Unhandled file untouched
    assert!(file_doc.exists());
    assert_eq!(std::fs::read(&file_doc).unwrap(), b"User manual");
}

#[test]
fn test_batch_processing_force_flag() {
    let in_dir = tempdir().expect("Failed to create in_dir");
    let out_dir = tempdir().expect("Failed to create out_dir");

    let file_stl = in_dir.path().join("part.stl");
    create_sample_stl(&file_stl);

    // Pre-create existing output file with placeholder data
    let existing_out = out_dir.path().join("part.3mf");
    File::create(&existing_out)
        .unwrap()
        .write_all(b"old placeholder data")
        .unwrap();

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .arg("--force")
        .output()
        .expect("Failed to execute stl23mf");

    assert!(output.status.success());

    // The file should have been overwritten with a valid 3MF
    let mesh = read_3mf_from_file(&existing_out).expect("Should be a valid 3MF");
    assert_eq!(mesh.triangle_count(), 1);
}

#[test]
fn test_batch_processing_skips_symlinks() {
    let in_dir = tempdir().expect("Failed to create in_dir");
    let out_dir = tempdir().expect("Failed to create out_dir");

    let file_stl = in_dir.path().join("real.stl");
    create_sample_stl(&file_stl);

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let sym_file = in_dir.path().join("symlink.stl");
        let _ = symlink(&file_stl, &sym_file);
    }

    let bin = env!("CARGO_BIN_EXE_stl23mf");
    let output = Command::new(bin)
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .output()
        .expect("Failed to execute stl23mf");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(stdout.contains("real.stl"));
    assert!(!stdout.contains("symlink.stl"));
    assert!(out_dir.path().join("real.3mf").exists());
    assert!(!out_dir.path().join("symlink.3mf").exists());
}
