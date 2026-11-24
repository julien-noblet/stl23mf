use std::io::{Cursor, Write};
use stl23mf::io::{
    load_mesh_with_thumbnail, read_3mf_from_file_with_thumbnail, read_stl_from_bytes,
    write_3mf_to_file_with_thumbnail,
};
use stl23mf::mesh::Mesh;
use stl23mf::repair::{MeshHealth, RepairLevel, RepairPipeline};
use stl23mf::thumbnail::{ThumbnailOptions, generate_thumbnail};
use tempfile::tempdir;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn assert_valid_png(bytes: &[u8]) {
    assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
    let decoder = png::Decoder::new(Cursor::new(bytes));
    let mut reader = decoder.read_info().expect("Valid PNG header");
    let mut buf = vec![0; reader.output_buffer_size()];
    reader.next_frame(&mut buf).expect("Valid PNG frame");
}

#[test]
fn test_hardening_ascii_stl_uppercase_and_scientific_notation_pipeline() {
    let ascii_content = "\
SOLID CAD_EXPORT\r\n\
  FACET NORMAL 0.000000e+00 0.000000e+00 1.000000e+00\r\n\
    OUTER LOOP\r\n\
      VERTEX 1.000000e-02 2.500000E+01 0.000000e+00\r\n\
      VERTEX 2.000000e-02 2.500000E+01 0.000000e+00\r\n\
      VERTEX 1.500000e-02 2.600000E+01 0.000000e+00\r\n\
    ENDLOOP\r\n\
  ENDFACET\r\n\
ENDSOLID CAD_EXPORT\r\n";

    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("cad.stl");
    let out_3mf = dir.path().join("cad.3mf");
    std::fs::write(&stl_path, ascii_content.as_bytes()).unwrap();

    let (mut mesh, _) = load_mesh_with_thumbnail(&stl_path)
        .expect("Should load ASCII STL with uppercase keywords and scientific notation");
    assert_eq!(mesh.triangle_count(), 1);
    assert!((mesh.vertices[0].x - 0.01).abs() < 1e-5);
    assert!((mesh.vertices[0].y - 25.0).abs() < 1e-5);

    let report = RepairPipeline::new(RepairLevel::Light).apply(&mut mesh);
    assert_eq!(report.final_triangles, 1);

    let thumb = generate_thumbnail(&mesh, &ThumbnailOptions::default()).unwrap();
    write_3mf_to_file_with_thumbnail(&out_3mf, &mesh, Some(&thumb)).unwrap();

    let (reloaded, reloaded_thumb) = read_3mf_from_file_with_thumbnail(&out_3mf).unwrap();
    assert_eq!(reloaded.triangle_count(), 1);
    assert_valid_png(&reloaded_thumb.unwrap());
}

#[test]
fn test_hardening_binary_stl_with_solid_header_and_padding_pipeline() {
    let mut data = Vec::new();
    let header_str = "solid Output from CAD software with special formatting header";
    let mut header = [0u8; 80];
    header[..header_str.len()].copy_from_slice(header_str.as_bytes());
    data.extend_from_slice(&header);
    data.extend_from_slice(&1u32.to_le_bytes());

    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&1.0f32.to_le_bytes());
    for v in [[0.0f32, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]] {
        for c in v {
            data.extend_from_slice(&c.to_le_bytes());
        }
    }
    data.extend_from_slice(&0u16.to_le_bytes());
    data.extend_from_slice(&[0xff; 32]);

    let dir = tempdir().unwrap();
    let stl_path = dir.path().join("bin_solid.stl");
    let out_3mf = dir.path().join("bin_solid.3mf");
    std::fs::write(&stl_path, &data).unwrap();

    let (mut mesh, _) = load_mesh_with_thumbnail(&stl_path)
        .expect("Should correctly autodetect binary STL with solid prefix and padding");
    RepairPipeline::new(RepairLevel::Light).apply(&mut mesh);
    let thumb = generate_thumbnail(&mesh, &ThumbnailOptions::default()).unwrap();
    write_3mf_to_file_with_thumbnail(&out_3mf, &mesh, Some(&thumb)).unwrap();

    let (reloaded, reloaded_thumb) = read_3mf_from_file_with_thumbnail(&out_3mf).unwrap();
    assert_eq!(reloaded.triangle_count(), 1);
    assert_valid_png(&reloaded_thumb.unwrap());
}

#[test]
fn test_hardening_non_finite_coordinate_rejection() {
    let mut data = vec![0u8; 80];
    data.extend_from_slice(&1u32.to_le_bytes());
    data.extend_from_slice(&[0u8; 12]);
    data.extend_from_slice(&f32::NAN.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&[0u8; 26]);

    assert!(read_stl_from_bytes(&data).is_err());

    let inf_ascii = "solid test\nfacet normal 0 0 1\nouter loop\nvertex inf 0.0 0.0\nvertex 1.0 0.0 0.0\nvertex 0.0 1.0 0.0\nendloop\nendfacet\nendsolid\n";
    assert!(read_stl_from_bytes(inf_ascii.as_bytes()).is_err());
}

#[test]
fn test_hardening_3mf_namespaced_xml_and_non_self_closing_tags_pipeline() {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

        zip.start_file("_rels/.rels", options).unwrap();
        let rels = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>"#;
        zip.write_all(rels.as_bytes()).unwrap();

        zip.start_file("3D/3dmodel.model", options).unwrap();
        let model_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<m:model xmlns:m="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <m:resources>
    <m:object id="1" type="model">
      <m:mesh>
        <m:vertices>
          <m:vertex x="0.0" y="0.0" z="0.0"></m:vertex>
          <m:vertex x="10.0" y="0.0" z="0.0"></m:vertex>
          <m:vertex x="0.0" y="10.0" z="0.0"></m:vertex>
        </m:vertices>
        <m:triangles>
          <m:triangle v1="0" v2="1" v3="2"></m:triangle>
        </m:triangles>
      </m:mesh>
    </m:object>
  </m:resources>
  <m:build>
    <m:item objectid="1" />
  </m:build>
</m:model>"#;
        zip.write_all(model_xml.as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    let dir = tempdir().unwrap();
    let in_3mf = dir.path().join("ns_in.3mf");
    let out_3mf = dir.path().join("ns_out.3mf");
    std::fs::write(&in_3mf, buf.into_inner()).unwrap();

    let (mut mesh, thumb) = load_mesh_with_thumbnail(&in_3mf)
        .expect("Should load 3MF containing namespace prefixes and non-self-closing tags");
    assert!(thumb.is_none());

    RepairPipeline::new(RepairLevel::Light).apply(&mut mesh);
    let new_thumb = generate_thumbnail(&mesh, &ThumbnailOptions::default()).unwrap();
    write_3mf_to_file_with_thumbnail(&out_3mf, &mesh, Some(&new_thumb)).unwrap();

    let (reloaded, reloaded_thumb) = read_3mf_from_file_with_thumbnail(&out_3mf).unwrap();
    assert_eq!(reloaded.triangle_count(), 1);
    assert_valid_png(&reloaded_thumb.unwrap());
}

#[test]
fn test_hardening_3mf_rejects_out_of_bounds_indices() {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

        zip.start_file("3D/3dmodel.model", options).unwrap();
        let model_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="0.0" y="0.0" z="0.0" />
          <vertex x="1.0" y="0.0" z="0.0" />
          <vertex x="0.0" y="1.0" z="0.0" />
        </vertices>
        <triangles>
          <triangle v1="0" v2="42" v3="2" />
        </triangles>
      </mesh>
    </object>
  </resources>
  <build>
    <item objectid="1" />
  </build>
</model>"#;
        zip.write_all(model_xml.as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    let temp_file = tempfile::Builder::new().suffix(".3mf").tempfile().unwrap();
    std::fs::write(temp_file.path(), buf.into_inner()).unwrap();

    let res = load_mesh_with_thumbnail(temp_file.path());
    assert!(
        res.is_err(),
        "Must reject 3MF with out-of-bounds vertex reference"
    );
    assert!(format!("{}", res.unwrap_err()).contains("out-of-bounds"));
}

#[test]
fn test_hardening_3mf_windows_backslash_paths_roundtrip() {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

        zip.start_file(r"3D\3dmodel.model", options).unwrap();
        let model_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="0" y="0" z="0"/>
          <vertex x="1" y="0" z="0"/>
          <vertex x="0" y="1" z="0"/>
        </vertices>
        <triangles>
          <triangle v1="0" v2="1" v3="2"/>
        </triangles>
      </mesh>
    </object>
  </resources>
  <build>
    <item objectid="1"/>
  </build>
</model>"#;
        zip.write_all(model_xml.as_bytes()).unwrap();

        zip.start_file(r"Metadata\thumbnail.png", options).unwrap();
        zip.write_all(b"fake_png_data").unwrap();
        zip.finish().unwrap();
    }

    let dir = tempdir().unwrap();
    let in_3mf = dir.path().join("win_in.3mf");
    let out_3mf = dir.path().join("win_out.3mf");
    std::fs::write(&in_3mf, buf.into_inner()).unwrap();

    let (mut mesh, thumb) = load_mesh_with_thumbnail(&in_3mf)
        .expect("Should resolve model and thumbnail in 3MF with Windows backslashes");
    assert_eq!(thumb, Some(b"fake_png_data".to_vec()));

    RepairPipeline::new(RepairLevel::Light).apply(&mut mesh);
    write_3mf_to_file_with_thumbnail(&out_3mf, &mesh, thumb.as_deref()).unwrap();

    let (reloaded, reloaded_thumb) = read_3mf_from_file_with_thumbnail(&out_3mf).unwrap();
    assert_eq!(reloaded.triangle_count(), 1);
    assert_eq!(reloaded_thumb, Some(b"fake_png_data".to_vec()));
}

#[test]
fn test_hardening_flat_2d_mesh_pipeline_and_thumbnail() {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(50.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(50.0, 50.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 50.0, 0.0);
    mesh.add_triangle(v0, v1, v2);
    mesh.add_triangle(v0, v2, v3);

    let pipeline = RepairPipeline::new(RepairLevel::Max);
    let report = pipeline.apply(&mut mesh);
    assert_eq!(report.final_triangles, 2);
    assert!(!MeshHealth::analyze(&mesh).is_watertight);

    // Ultra must roll back safely on flat 2D plane without panic or empty mesh
    let ultra_report = RepairPipeline::new(RepairLevel::Ultra).apply(&mut mesh);
    assert_eq!(ultra_report.final_triangles, 2);

    let dir = tempdir().unwrap();
    let out_3mf = dir.path().join("flat2d.3mf");
    let thumb = generate_thumbnail(&mesh, &ThumbnailOptions::default())
        .expect("Thumbnail renderer must succeed on flat 2D plane without division by zero");
    assert_valid_png(&thumb);
    write_3mf_to_file_with_thumbnail(&out_3mf, &mesh, Some(&thumb)).unwrap();
    let (reloaded, reloaded_thumb) = read_3mf_from_file_with_thumbnail(&out_3mf).unwrap();
    assert_eq!(reloaded.triangle_count(), 2);
    assert_valid_png(&reloaded_thumb.unwrap());
}
