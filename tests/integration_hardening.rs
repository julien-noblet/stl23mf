use std::io::Cursor;
use std::io::Write;
use stl23mf::io::{
    load_mesh_with_thumbnail, read_stl_from_bytes, write_3mf_to_bytes_with_thumbnail,
};
use stl23mf::mesh::{Mesh, Vertex};
use stl23mf::repair::{RepairLevel, RepairPipeline};
use stl23mf::thumbnail::{generate_thumbnail, ThumbnailOptions};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[test]
fn test_hardening_ascii_stl_uppercase_and_scientific_notation() {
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

    let mesh = read_stl_from_bytes(ascii_content.as_bytes())
        .expect("Should parse ASCII STL with uppercase keywords and scientific notation");

    assert_eq!(mesh.triangle_count(), 1);
    assert_eq!(mesh.vertex_count(), 3);
    assert!((mesh.vertices[0].x - 0.01).abs() < 1e-5);
    assert!((mesh.vertices[0].y - 25.0).abs() < 1e-5);
}

#[test]
fn test_hardening_binary_stl_with_solid_header_and_padding() {
    let mut data = Vec::new();
    // 80-byte header starting with "solid"
    let header_str = "solid Output from CAD software with special formatting header";
    let mut header = [0u8; 80];
    header[..header_str.len()].copy_from_slice(header_str.as_bytes());
    data.extend_from_slice(&header);

    // Number of triangles = 1
    data.extend_from_slice(&1u32.to_le_bytes());

    // 1 Facet: normal (12 bytes) + 3 vertices (36 bytes) + attribute byte count (2 bytes) = 50 bytes
    // Normal: (0, 0, 1)
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&1.0f32.to_le_bytes());
    // V1: (0, 0, 0)
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    // V2: (10, 0, 0)
    data.extend_from_slice(&10.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    // V3: (0, 10, 0)
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&10.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    // Attribute byte count = 0
    data.extend_from_slice(&0u16.to_le_bytes());

    // Add 32 bytes of trailing metadata/padding
    data.extend_from_slice(&[0xff; 32]);

    let mesh = read_stl_from_bytes(&data)
        .expect("Should correctly autodetect binary STL with solid prefix and padding");

    assert_eq!(mesh.triangle_count(), 1);
    assert_eq!(mesh.vertex_count(), 3);
}

#[test]
fn test_hardening_non_finite_coordinate_rejection() {
    // Binary STL with NaN
    let mut data = vec![0u8; 80]; // header
    data.extend_from_slice(&1u32.to_le_bytes()); // 1 triangle
                                                 // Normal
    data.extend_from_slice(&[0u8; 12]);
    // V1 with NaN in X
    data.extend_from_slice(&f32::NAN.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    data.extend_from_slice(&0.0f32.to_le_bytes());
    // V2
    data.extend_from_slice(&[0u8; 12]);
    // V3
    data.extend_from_slice(&[0u8; 12]);
    // Attribute byte count
    data.extend_from_slice(&[0u8; 2]);

    let res = read_stl_from_bytes(&data);
    assert!(
        res.is_err(),
        "Binary STL with NaN coordinate must be rejected"
    );

    // ASCII STL with Infinity
    let inf_ascii = "solid test\nfacet normal 0 0 1\nouter loop\nvertex inf 0.0 0.0\nvertex 1.0 0.0 0.0\nvertex 0.0 1.0 0.0\nendloop\nendfacet\nendsolid\n";
    let res_ascii = read_stl_from_bytes(inf_ascii.as_bytes());
    assert!(
        res_ascii.is_err(),
        "ASCII STL with Inf coordinate must be rejected"
    );
}

#[test]
fn test_hardening_3mf_namespaced_xml_and_non_self_closing_tags() {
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

    let zip_bytes = buf.into_inner();
    let temp_file = tempfile::Builder::new().suffix(".3mf").tempfile().unwrap();
    std::fs::write(temp_file.path(), &zip_bytes).unwrap();

    let (mesh, thumb) = load_mesh_with_thumbnail(temp_file.path())
        .expect("Should load 3MF containing namespace prefixes and non-self-closing tags");

    assert_eq!(mesh.vertex_count(), 3);
    assert_eq!(mesh.triangle_count(), 1);
    assert!(thumb.is_none());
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
          <!-- Vertex 42 does not exist! -->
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

    let zip_bytes = buf.into_inner();
    let temp_file = tempfile::Builder::new().suffix(".3mf").tempfile().unwrap();
    std::fs::write(temp_file.path(), &zip_bytes).unwrap();

    let res = load_mesh_with_thumbnail(temp_file.path());
    assert!(
        res.is_err(),
        "Must reject 3MF with out-of-bounds vertex reference"
    );
    let err_msg = format!("{}", res.unwrap_err());
    assert!(err_msg.contains("out-of-bounds"));
}

#[test]
fn test_hardening_3mf_windows_backslash_paths() {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

        // Windows-style directory separator in zip entry path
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

    let zip_bytes = buf.into_inner();
    let temp_file = tempfile::Builder::new().suffix(".3mf").tempfile().unwrap();
    std::fs::write(temp_file.path(), &zip_bytes).unwrap();

    let (mesh, thumb) = load_mesh_with_thumbnail(temp_file.path())
        .expect("Should resolve model and thumbnail in 3MF with Windows backslashes");

    assert_eq!(mesh.vertex_count(), 3);
    assert_eq!(mesh.triangle_count(), 1);
    assert_eq!(thumb, Some(b"fake_png_data".to_vec()));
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

    // Apply repair pipeline at max level
    let mut pipeline = RepairPipeline::new(RepairLevel::Max);
    let report = pipeline.apply(&mut mesh);
    assert_eq!(report.final_triangles, 2);

    // Generate thumbnail on flat 2D plane
    let thumb_res = generate_thumbnail(&mesh, &ThumbnailOptions::default());
    assert!(
        thumb_res.is_ok(),
        "Thumbnail renderer must succeed on flat 2D plane without division by zero"
    );
    let png_bytes = thumb_res.unwrap();
    assert!(png_bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]));
}
