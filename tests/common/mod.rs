#![allow(dead_code)]

use std::fs::File;
use std::io::Write;
use std::path::Path;

use assert_cmd::Command;
use stl23mf::io::{
    read_3mf_from_file, read_3mf_from_file_with_thumbnail, write_3mf_to_file_with_thumbnail,
};
use stl23mf::{Mesh, MeshHealth};

pub fn stl23mf_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stl23mf"))
}

pub fn write_ascii_stl(path: &Path, content: &str) {
    let mut f = File::create(path).expect("create ASCII STL");
    f.write_all(content.as_bytes()).expect("write ASCII STL");
}

pub fn write_binary_stl(path: &Path, triangles: &[([f32; 3], [f32; 3], [f32; 3])]) {
    let mut data = Vec::with_capacity(84 + triangles.len() * 50);
    data.extend_from_slice(&[b' '; 80]);
    data.extend_from_slice(&(triangles.len() as u32).to_le_bytes());

    for &(v1, v2, v3) in triangles {
        data.extend_from_slice(&0.0f32.to_le_bytes());
        data.extend_from_slice(&0.0f32.to_le_bytes());
        data.extend_from_slice(&1.0f32.to_le_bytes());
        for v in [v1, v2, v3] {
            for c in v {
                data.extend_from_slice(&c.to_le_bytes());
            }
        }
        data.extend_from_slice(&0u16.to_le_bytes());
    }

    std::fs::write(path, data).expect("write binary STL");
}

pub fn write_subdivided_plane_stl(path: &Path, n: usize) {
    let mut content = String::from("solid grid\n");
    for y in 0..n {
        for x in 0..n {
            let x0 = x as f32;
            let x1 = (x + 1) as f32;
            let y0 = y as f32;
            let y1 = (y + 1) as f32;

            content.push_str(&format!(
                "facet normal 0 0 1\n  outer loop\n    vertex {} {} 0\n    vertex {} {} 0\n    vertex {} {} 0\n  endloop\nendfacet\n",
                x0, y0, x1, y0, x1, y1
            ));
            content.push_str(&format!(
                "facet normal 0 0 1\n  outer loop\n    vertex {} {} 0\n    vertex {} {} 0\n    vertex {} {} 0\n  endloop\nendfacet\n",
                x0, y0, x1, y1, x0, y1
            ));
        }
    }
    content.push_str("endsolid grid\n");
    write_ascii_stl(path, &content);
}

pub fn make_cube_mesh(origin: [f32; 3], size: f32) -> Mesh {
    let [ox, oy, oz] = origin;
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(ox, oy, oz);
    let v1 = mesh.add_vertex(ox + size, oy, oz);
    let v2 = mesh.add_vertex(ox + size, oy + size, oz);
    let v3 = mesh.add_vertex(ox, oy + size, oz);
    let v4 = mesh.add_vertex(ox, oy, oz + size);
    let v5 = mesh.add_vertex(ox + size, oy, oz + size);
    let v6 = mesh.add_vertex(ox + size, oy + size, oz + size);
    let v7 = mesh.add_vertex(ox, oy + size, oz + size);

    mesh.add_triangle(v0, v2, v1);
    mesh.add_triangle(v0, v3, v2);
    mesh.add_triangle(v4, v5, v6);
    mesh.add_triangle(v4, v6, v7);
    mesh.add_triangle(v0, v1, v5);
    mesh.add_triangle(v0, v5, v4);
    mesh.add_triangle(v3, v6, v2);
    mesh.add_triangle(v3, v7, v6);
    mesh.add_triangle(v0, v4, v7);
    mesh.add_triangle(v0, v7, v3);
    mesh.add_triangle(v1, v2, v6);
    mesh.add_triangle(v1, v6, v5);
    mesh
}

pub fn mesh_to_binary_stl_triangles(mesh: &Mesh) -> Vec<([f32; 3], [f32; 3], [f32; 3])> {
    mesh.triangles
        .iter()
        .map(|t| {
            let v1 = mesh.vertices[t.v1 as usize];
            let v2 = mesh.vertices[t.v2 as usize];
            let v3 = mesh.vertices[t.v3 as usize];
            ([v1.x, v1.y, v1.z], [v2.x, v2.y, v2.z], [v3.x, v3.y, v3.z])
        })
        .collect()
}

pub fn write_cube_stl(path: &Path) {
    let mesh = make_cube_mesh([0.0, 0.0, 0.0], 10.0);
    let tris = mesh_to_binary_stl_triangles(&mesh);
    write_binary_stl(path, &tris);
}

pub fn write_open_cube_stl(path: &Path) {
    let mut mesh = make_cube_mesh([0.0, 0.0, 0.0], 10.0);
    // Remove the 2 top triangles (indices 2 and 3)
    mesh.triangles.drain(2..4);
    let tris = mesh_to_binary_stl_triangles(&mesh);
    write_binary_stl(path, &tris);
}

pub fn write_cube_with_island_stl(path: &Path) {
    let mut mesh = make_cube_mesh([0.0, 0.0, 0.0], 10.0);
    let s0 = mesh.add_vertex(50.0, 50.0, 50.0);
    let s1 = mesh.add_vertex(51.0, 50.0, 50.0);
    let s2 = mesh.add_vertex(50.0, 51.0, 50.0);
    mesh.add_triangle(s0, s1, s2);
    let tris = mesh_to_binary_stl_triangles(&mesh);
    write_binary_stl(path, &tris);
}

pub fn write_cube_with_fin_stl(path: &Path) {
    let mut mesh = make_cube_mesh([0.0, 0.0, 0.0], 10.0);
    let tip = mesh.add_vertex(20.0, 5.0, 0.0);
    mesh.add_triangle(1, tip, 2);
    let tris = mesh_to_binary_stl_triangles(&mesh);
    write_binary_stl(path, &tris);
}

pub fn write_non_manifold_voxel_target_stl(path: &Path) {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(100.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(100.0, 6.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 6.0, 0.0);
    let v4 = mesh.add_vertex(0.0, 0.0, 6.0);
    let v5 = mesh.add_vertex(100.0, 0.0, 6.0);
    let v6 = mesh.add_vertex(100.0, 6.0, 6.0);
    let v7 = mesh.add_vertex(0.0, 6.0, 6.0);

    mesh.add_triangle(v0, v2, v1);
    mesh.add_triangle(v0, v3, v2);
    mesh.add_triangle(v4, v5, v6);
    mesh.add_triangle(v4, v6, v7);
    mesh.add_triangle(v0, v1, v5);
    mesh.add_triangle(v0, v5, v4);
    mesh.add_triangle(v3, v6, v2);
    mesh.add_triangle(v3, v7, v6);
    mesh.add_triangle(v0, v4, v7);
    mesh.add_triangle(v0, v7, v3);
    mesh.add_triangle(v1, v2, v6);
    mesh.add_triangle(v1, v6, v5);

    let tip = mesh.add_vertex(104.0, 3.0, 0.0);
    mesh.add_triangle(v1, tip, v2);
    let tris = mesh_to_binary_stl_triangles(&mesh);
    write_binary_stl(path, &tris);
}

pub fn write_3mf_with_thumbnail(path: &Path, mesh: &Mesh, thumb: Option<&[u8]>) {
    write_3mf_to_file_with_thumbnail(path, mesh, thumb).expect("write 3MF");
}

pub fn write_3mf_assembly(path: &Path) {
    use std::io::Cursor;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        let rels = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>"#;
        zip.start_file("_rels/.rels", options).unwrap();
        zip.write_all(rels.as_bytes()).unwrap();

        let content_types = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>"#;
        zip.start_file("[Content_Types].xml", options).unwrap();
        zip.write_all(content_types.as_bytes()).unwrap();

        // Object 1: closed 10x10x10 cube at origin
        // Object 2: component assembly referencing Object 1 twice, translated +20 on X for second
        let model_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="0" y="0" z="0"/>
          <vertex x="10" y="0" z="0"/>
          <vertex x="10" y="10" z="0"/>
          <vertex x="0" y="10" z="0"/>
          <vertex x="0" y="0" z="10"/>
          <vertex x="10" y="0" z="10"/>
          <vertex x="10" y="10" z="10"/>
          <vertex x="0" y="10" z="10"/>
        </vertices>
        <triangles>
          <triangle v1="0" v2="2" v3="1"/>
          <triangle v1="0" v2="3" v3="2"/>
          <triangle v1="4" v2="5" v3="6"/>
          <triangle v1="4" v2="6" v3="7"/>
          <triangle v1="0" v2="1" v3="5"/>
          <triangle v1="0" v2="5" v3="4"/>
          <triangle v1="3" v2="6" v3="2"/>
          <triangle v1="3" v2="7" v3="6"/>
          <triangle v1="0" v2="4" v3="7"/>
          <triangle v1="0" v2="7" v3="3"/>
          <triangle v1="1" v2="2" v3="6"/>
          <triangle v1="1" v2="6" v3="5"/>
        </triangles>
      </mesh>
    </object>
    <object id="2" type="model">
      <components>
        <component objectid="1" transform="1 0 0 0 1 0 0 0 1 0 0 0"/>
        <component objectid="1" transform="1 0 0 0 1 0 0 0 1 20 0 0"/>
      </components>
    </object>
  </resources>
  <build>
    <item objectid="2" transform="1 0 0 0 1 0 0 0 1 0 5 0"/>
  </build>
</model>"#;
        zip.start_file("3D/3dmodel.model", options).unwrap();
        zip.write_all(model_xml.as_bytes()).unwrap();
        zip.finish().unwrap();
    }
    std::fs::write(path, buf.into_inner()).expect("write assembly 3MF");
}

pub fn read_3mf_and_health(path: &Path) -> (Mesh, MeshHealth) {
    let mesh = read_3mf_from_file(path).expect("read 3MF");
    let health = MeshHealth::analyze(&mesh);
    (mesh, health)
}

pub fn read_3mf_with_thumb_and_health(path: &Path) -> (Mesh, Option<Vec<u8>>, MeshHealth) {
    let (mesh, thumb) = read_3mf_from_file_with_thumbnail(path).expect("read 3MF with thumbnail");
    let health = MeshHealth::analyze(&mesh);
    (mesh, thumb, health)
}

pub fn assert_watertight_3mf(path: &Path) -> Mesh {
    let (mesh, health) = read_3mf_and_health(path);
    assert!(
        health.is_watertight,
        "Expected watertight 3MF at {}, got: {}",
        path.display(),
        health.summary_line()
    );
    assert_eq!(health.open_edges, 0);
    assert_eq!(health.non_manifold_edges, 0);
    mesh
}
