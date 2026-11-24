mod common;

use predicates::prelude::*;
use std::fs::{File, create_dir_all};
use std::io::Write;
use tempfile::tempdir;

use stl23mf::Mesh;
use stl23mf::io::{
    read_3mf_from_file, read_3mf_from_file_with_thumbnail, write_3mf_to_file,
    write_3mf_to_file_with_thumbnail,
};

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
    common::write_ascii_stl(path, content);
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

    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .assert()
        .success()
        .stdout(
            predicate::str::contains("File")
                .and(predicate::str::contains("part.stl"))
                .and(predicate::str::contains("model.3mf"))
                .and(predicate::str::contains("license.txt"))
                .and(predicate::str::contains("Summary:")),
        );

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

    common::stl23mf_cmd().arg(in_dir.path()).assert().success();

    let generated_3mf = in_dir.path().join("widget.3mf");
    assert!(generated_3mf.exists());
    assert!(file_doc.exists());
    assert_eq!(std::fs::read(&file_doc).unwrap(), b"User manual");
}

#[test]
fn test_batch_processing_force_flag() {
    let in_dir = tempdir().expect("Failed to create in_dir");
    let out_dir = tempdir().expect("Failed to create out_dir");

    let file_stl = in_dir.path().join("part.stl");
    create_sample_stl(&file_stl);

    let existing_out = out_dir.path().join("part.3mf");
    File::create(&existing_out)
        .unwrap()
        .write_all(b"old placeholder data")
        .unwrap();

    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .arg("--force")
        .assert()
        .success();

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

    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .assert()
        .success()
        .stdout(
            predicate::str::contains("real.stl").and(predicate::str::contains("symlink.stl").not()),
        );

    assert!(out_dir.path().join("real.3mf").exists());
    assert!(!out_dir.path().join("symlink.3mf").exists());
}

#[test]
fn test_batch_fault_tolerant_exits_nonzero_and_converts_valid_files() {
    let in_dir = tempdir().unwrap();
    let out_dir = tempdir().unwrap();

    common::write_cube_stl(&in_dir.path().join("good.stl"));
    let mut bad_bytes = vec![0u8; 80];
    bad_bytes.extend_from_slice(&100u32.to_le_bytes());
    std::fs::write(in_dir.path().join("corrupt.stl"), bad_bytes).unwrap();

    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .arg("--non-interactive")
        .assert()
        .failure()
        .stdout(
            predicate::str::contains("Failed")
                .and(predicate::str::contains("1 error(s)"))
                .and(predicate::str::contains("good.stl")),
        )
        .stderr(predicate::str::contains(
            "Batch processing completed with 1 error(s)",
        ));

    common::assert_watertight_3mf(&out_dir.path().join("good.3mf"));
    assert!(!out_dir.path().join("corrupt.3mf").exists());
}

#[test]
fn test_batch_stdin_overwrite_prompt_decline_and_accept() {
    let in_dir = tempdir().unwrap();
    let out_dir = tempdir().unwrap();

    common::write_cube_stl(&in_dir.path().join("part.stl"));
    let existing = out_dir.path().join("part.3mf");
    std::fs::write(&existing, b"placeholder").unwrap();

    // Decline overwrite via stdin -> skips and keeps placeholder
    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .write_stdin("n\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("Skipped"));
    assert_eq!(std::fs::read(&existing).unwrap(), b"placeholder");

    // Accept overwrite via stdin -> overwrites with valid watertight 3MF
    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(out_dir.path())
        .write_stdin("y\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("Converted"));
    common::assert_watertight_3mf(&existing);
}

#[test]
fn test_batch_flags_auto_heal_thumbnail_planar_nested_and_empty() {
    let in_dir = tempdir().unwrap();
    let out_dir = in_dir.path().join("nested_out");

    common::write_cube_with_island_stl(&in_dir.path().join("island.stl"));
    let cube_3mf = in_dir.path().join("with_thumb.3mf");
    write_3mf_to_file_with_thumbnail(
        &cube_3mf,
        &common::make_cube_mesh([0.0, 0.0, 0.0], 10.0),
        Some(b"OLD_THUMB"),
    )
    .unwrap();

    // Run with --auto-heal, --no-thumbnail, --simplify-planar, nested output_dir inside input_dir
    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(&out_dir)
        .args(["--auto-heal", "--no-thumbnail", "--simplify-planar"])
        .assert()
        .success()
        .stdout(predicate::str::contains("2 files scanned"));

    let island_out = common::assert_watertight_3mf(&out_dir.join("island.3mf"));
    assert_eq!(island_out.triangle_count(), 12);
    let (_, no_t, _) = common::read_3mf_with_thumb_and_health(&out_dir.join("with_thumb.3mf"));
    assert!(no_t.is_none());

    // Re-run with --regenerate-thumbnail and --force
    common::stl23mf_cmd()
        .arg(in_dir.path())
        .arg("-o")
        .arg(&out_dir)
        .args(["--regenerate-thumbnail", "--force", "--non-interactive"])
        .assert()
        .success();

    let (_, regen_t) = read_3mf_from_file_with_thumbnail(&out_dir.join("with_thumb.3mf")).unwrap();
    assert!(regen_t.unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));

    // Empty directory batch
    let empty_dir = tempdir().unwrap();
    common::stl23mf_cmd()
        .arg(empty_dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Summary: 0 files scanned"));
}
