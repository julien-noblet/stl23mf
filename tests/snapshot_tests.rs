mod common;

use std::io::{Cursor, Read};
use std::path::PathBuf;
use stl23mf::io::{write_3mf_to_bytes, write_3mf_to_bytes_with_thumbnail};
use stl23mf::{
    BatchAction, BatchItemReport, BatchStatus, BatchSummary, FileType, Mesh, MeshHealth,
};
use zip::ZipArchive;

fn read_zip_entries(bytes: &[u8]) -> (String, String, String) {
    let mut zip = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut read_entry = |name: &str| -> String {
        let mut s = String::new();
        zip.by_name(name).unwrap().read_to_string(&mut s).unwrap();
        s
    };
    (
        read_entry("[Content_Types].xml"),
        read_entry("_rels/.rels"),
        read_entry("3D/3dmodel.model"),
    )
}

#[test]
fn snapshot_3mf_xml_without_thumbnail() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(0.0, 10.0, 0.0);
    mesh.add_triangle(v0, v1, v2);

    let bytes = write_3mf_to_bytes(&mesh).unwrap();
    let (content_types, rels, model) = read_zip_entries(&bytes);

    insta::assert_snapshot!("3mf_no_thumb_content_types", content_types);
    insta::assert_snapshot!("3mf_no_thumb_rels", rels);
    insta::assert_snapshot!("3mf_no_thumb_model", model);
}

#[test]
fn snapshot_3mf_xml_with_thumbnail() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(0.0, 10.0, 0.0);
    mesh.add_triangle(v0, v1, v2);

    let bytes = write_3mf_to_bytes_with_thumbnail(&mesh, Some(b"PNG")).unwrap();
    let (content_types, rels, _) = read_zip_entries(&bytes);

    insta::assert_snapshot!("3mf_with_thumb_content_types", content_types);
    insta::assert_snapshot!("3mf_with_thumb_rels", rels);
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for next in chars.by_ref() {
                if next == 'm' {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn snapshot_batch_summary_table_and_line() {
    let mut summary = BatchSummary::new();
    summary.add(BatchItemReport {
        relative_path: PathBuf::from("part.stl"),
        file_type: FileType::Stl,
        action: BatchAction::Converted,
        status: BatchStatus::Success,
        source_size: Some(2048),
        target_size: Some(1024),
        details: "[Manifold] 8 vert (16 welded), 12 tri (0 degen rem), 0 flipped".into(),
    });
    summary.add(BatchItemReport {
        relative_path: PathBuf::from("sub/existing.3mf"),
        file_type: FileType::ThreeMf,
        action: BatchAction::Repaired,
        status: BatchStatus::Success,
        source_size: Some(4096),
        target_size: Some(4096),
        details: "[Manifold] 8 vert (0 welded), 12 tri (0 degen rem), 0 flipped".into(),
    });
    summary.add(BatchItemReport {
        relative_path: PathBuf::from("docs/readme.txt"),
        file_type: FileType::Other("txt".into()),
        action: BatchAction::Copied,
        status: BatchStatus::Success,
        source_size: Some(512),
        target_size: Some(512),
        details: "Copied verbatim".into(),
    });
    summary.add(BatchItemReport {
        relative_path: PathBuf::from("skip.stl"),
        file_type: FileType::Stl,
        action: BatchAction::Skipped,
        status: BatchStatus::Skipped,
        source_size: Some(100),
        target_size: None,
        details: "Skipped overwrite".into(),
    });
    summary.add(BatchItemReport {
        relative_path: PathBuf::from("broken.stl"),
        file_type: FileType::Stl,
        action: BatchAction::Failed,
        status: BatchStatus::Error("truncated".into()),
        source_size: Some(84),
        target_size: None,
        details: "Read error: truncated".into(),
    });

    insta::assert_snapshot!("batch_summary_table", strip_ansi(&summary.render_table()));
    insta::assert_snapshot!("batch_summary_line", summary.render_summary_line());
}

#[test]
fn snapshot_mesh_health_reports() {
    let cube = common::make_cube_mesh([0.0, 0.0, 0.0], 10.0);
    let cube_health = MeshHealth::analyze(&cube);

    let mut open_nm = cube.clone();
    let tip = open_nm.add_vertex(20.0, 5.0, 0.0);
    open_nm.add_triangle(1, tip, 2);
    let open_nm_health = MeshHealth::analyze(&open_nm);

    let empty = Mesh::new();
    let empty_health = MeshHealth::analyze(&empty);

    insta::assert_snapshot!(
        "mesh_health_cube",
        format!(
            "{}\n{}",
            cube_health.summary_line(),
            cube_health.detailed_block(&cube)
        )
    );
    insta::assert_snapshot!(
        "mesh_health_non_manifold",
        format!(
            "{}\n{}",
            open_nm_health.summary_line(),
            open_nm_health.detailed_block(&open_nm)
        )
    );
    insta::assert_snapshot!(
        "mesh_health_empty",
        format!(
            "{}\n{}",
            empty_health.summary_line(),
            empty_health.detailed_block(&empty)
        )
    );
}
