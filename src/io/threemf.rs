use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::fs::File;
use std::io::{Cursor, Read, Seek, Write};
use std::path::Path;

use rayon::prelude::*;

use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::error::{Error, Result};
use crate::mesh::Mesh;

const CONTENT_TYPES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>
"#;

const CONTENT_TYPES_WITH_THUMBNAIL_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
  <Default Extension="png" ContentType="image/png"/>
</Types>
"#;

const RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#;

const RELS_WITH_THUMBNAIL_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
  <Relationship Target="/Metadata/thumbnail.png" Id="rel1" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail"/>
</Relationships>
"#;

pub fn write_3mf_to_file<P: AsRef<Path>>(path: P, mesh: &Mesh) -> Result<()> {
    write_3mf_to_file_with_thumbnail(path, mesh, None)
}

pub fn write_3mf_to_file_with_thumbnail<P: AsRef<Path>>(
    path: P,
    mesh: &Mesh,
    thumbnail: Option<&[u8]>,
) -> Result<()> {
    let file = File::create(path)?;
    write_3mf_with_thumbnail(file, mesh, thumbnail)
}

pub fn write_3mf_to_bytes(mesh: &Mesh) -> Result<Vec<u8>> {
    write_3mf_to_bytes_with_thumbnail(mesh, None)
}

pub fn write_3mf_to_bytes_with_thumbnail(
    mesh: &Mesh,
    thumbnail: Option<&[u8]>,
) -> Result<Vec<u8>> {
    let mut cursor = Cursor::new(Vec::new());
    write_3mf_with_thumbnail(&mut cursor, mesh, thumbnail)?;
    Ok(cursor.into_inner())
}

pub fn write_3mf<W: Write + Seek>(writer: W, mesh: &Mesh) -> Result<()> {
    write_3mf_with_thumbnail(writer, mesh, None)
}

pub fn write_3mf_with_thumbnail<W: Write + Seek>(
    writer: W,
    mesh: &Mesh,
    thumbnail: Option<&[u8]>,
) -> Result<()> {
    let mut zip = ZipWriter::new(writer);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    // 1. [Content_Types].xml
    zip.start_file("[Content_Types].xml", options)?;
    if thumbnail.is_some() {
        zip.write_all(CONTENT_TYPES_WITH_THUMBNAIL_XML.as_bytes())?;
    } else {
        zip.write_all(CONTENT_TYPES_XML.as_bytes())?;
    }

    // 2. _rels/.rels
    zip.start_file("_rels/.rels", options)?;
    if thumbnail.is_some() {
        zip.write_all(RELS_WITH_THUMBNAIL_XML.as_bytes())?;
    } else {
        zip.write_all(RELS_XML.as_bytes())?;
    }

    // 3. 3D/3dmodel.model
    zip.start_file("3D/3dmodel.model", options)?;
    let model_xml = generate_model_xml(mesh);
    zip.write_all(model_xml.as_bytes())?;

    // 4. Metadata/thumbnail.png if provided
    if let Some(thumb_data) = thumbnail {
        zip.start_file("Metadata/thumbnail.png", options)?;
        zip.write_all(thumb_data)?;
    }

    zip.finish()?;
    Ok(())
}

fn generate_model_xml(mesh: &Mesh) -> String {
    const CHUNK_SIZE: usize = 20_000;

    let vertex_chunks: Vec<String> = mesh
        .vertices
        .par_chunks(CHUNK_SIZE)
        .map(|chunk| {
            let mut buf = String::with_capacity(chunk.len() * 45);
            for v in chunk {
                let _ = writeln!(buf, "          <vertex x=\"{}\" y=\"{}\" z=\"{}\"/>", v.x, v.y, v.z);
            }
            buf
        })
        .collect();

    let triangle_chunks: Vec<String> = mesh
        .triangles
        .par_chunks(CHUNK_SIZE)
        .map(|chunk| {
            let mut buf = String::with_capacity(chunk.len() * 45);
            for t in chunk {
                let _ = writeln!(buf, "          <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>", t.v1, t.v2, t.v3);
            }
            buf
        })
        .collect();

    let mut xml =
        String::with_capacity(1024 + mesh.vertices.len() * 45 + mesh.triangles.len() * 45);
    xml.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    xml.push('\n');
    xml.push_str(r#"<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">"#);
    xml.push_str(
        "\n  <resources>\n    <object id=\"1\" type=\"model\">\n      <mesh>\n        <vertices>\n",
    );

    for chunk in vertex_chunks {
        xml.push_str(&chunk);
    }

    xml.push_str("        </vertices>\n        <triangles>\n");

    for chunk in triangle_chunks {
        xml.push_str(&chunk);
    }

    xml.push_str("        </triangles>\n      </mesh>\n    </object>\n  </resources>\n");
    xml.push_str("  <build>\n    <item objectid=\"1\"/>\n  </build>\n</model>\n");

    xml
}

pub fn read_3mf_from_file<P: AsRef<Path>>(path: P) -> Result<Mesh> {
    let (mesh, _) = read_3mf_from_file_with_thumbnail(path)?;
    Ok(mesh)
}

pub fn read_3mf_from_file_with_thumbnail<P: AsRef<Path>>(
    path: P,
) -> Result<(Mesh, Option<Vec<u8>>)> {
    let file = File::open(path)?;
    read_3mf_with_thumbnail(file)
}

pub fn read_3mf_from_bytes(bytes: &[u8]) -> Result<Mesh> {
    let cursor = Cursor::new(bytes);
    read_3mf(cursor)
}

pub fn read_3mf_from_bytes_with_thumbnail(bytes: &[u8]) -> Result<(Mesh, Option<Vec<u8>>)> {
    let cursor = Cursor::new(bytes);
    read_3mf_with_thumbnail(cursor)
}

pub fn read_3mf<R: Read + Seek>(reader: R) -> Result<Mesh> {
    let (mesh, _) = read_3mf_with_thumbnail(reader)?;
    Ok(mesh)
}

pub fn read_3mf_with_thumbnail<R: Read + Seek>(reader: R) -> Result<(Mesh, Option<Vec<u8>>)> {
    let mut archive = ZipArchive::new(reader)
        .map_err(|e| Error::ThreeMf(format!("Invalid or corrupted 3MF ZIP archive: {}", e)))?;

    let model_path = locate_model_path(&mut archive)?;
    let mut model_xml = String::new();
    {
        let mut model_file = archive.by_name(&model_path).map_err(|e| {
            Error::ThreeMf(format!(
                "Failed to open 3D model XML entry '{}': {}",
                model_path, e
            ))
        })?;
        model_file.read_to_string(&mut model_xml)?;
    }

    let mesh = parse_model_xml(&model_xml)?;

    let thumbnail = if let Some(thumb_path) = locate_thumbnail_path(&mut archive) {
        if let Ok(mut thumb_file) = archive.by_name(&thumb_path) {
            let mut thumb_bytes = Vec::new();
            if thumb_file.read_to_end(&mut thumb_bytes).is_ok() {
                Some(thumb_bytes)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    Ok((mesh, thumbnail))
}

fn locate_model_path<R: Read + Seek>(archive: &mut ZipArchive<R>) -> Result<String> {
    let target_opt = if let Ok(mut rels_file) = archive.by_name("_rels/.rels") {
        let mut rels_xml = String::new();
        if rels_file.read_to_string(&mut rels_xml).is_ok() {
            extract_model_target_from_rels(&rels_xml)
        } else {
            None
        }
    } else {
        None
    };

    if let Some(target) = target_opt {
        let clean_target = target.trim_start_matches('/').to_string();
        if archive.by_name(&clean_target).is_ok() {
            return Ok(clean_target);
        }
    }

    if archive.by_name("3D/3dmodel.model").is_ok() {
        return Ok("3D/3dmodel.model".to_string());
    }

    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name();
            if name.ends_with(".model") {
                return Ok(name.to_string());
            }
        }
    }

    Err(Error::ThreeMf(
        "Could not locate 3D model XML file in 3MF archive".to_string(),
    ))
}

fn extract_model_target_from_rels(xml: &str) -> Option<String> {
    let mut reader = XmlReader::from_str(xml);
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e))
                if e.name().as_ref() == b"Relationship" =>
            {
                let mut is_model = false;
                let mut target = None;

                for attr in e.attributes().flatten() {
                    match attr.key.as_ref() {
                        b"Type" => {
                            let val = String::from_utf8_lossy(&attr.value);
                            if val.contains("3dmodel") {
                                is_model = true;
                            }
                        }
                        b"Target" => {
                            target = Some(String::from_utf8_lossy(&attr.value).to_string());
                        }
                        _ => {}
                    }
                }

                if is_model && target.is_some() {
                    return target;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

fn locate_thumbnail_path<R: Read + Seek>(archive: &mut ZipArchive<R>) -> Option<String> {
    let target_opt = if let Ok(mut rels_file) = archive.by_name("_rels/.rels") {
        let mut rels_xml = String::new();
        if rels_file.read_to_string(&mut rels_xml).is_ok() {
            extract_thumbnail_target_from_rels(&rels_xml)
        } else {
            None
        }
    } else {
        None
    };

    if let Some(target) = target_opt {
        let clean_target = target.trim_start_matches('/').to_string();
        if archive.by_name(&clean_target).is_ok() {
            return Some(clean_target);
        }
    }

    if archive.by_name("Metadata/thumbnail.png").is_ok() {
        return Some("Metadata/thumbnail.png".to_string());
    }
    if archive.by_name("Metadata/thumbnail.jpg").is_ok() {
        return Some("Metadata/thumbnail.jpg".to_string());
    }

    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name();
            if name.starts_with("Metadata/")
                && (name.ends_with(".png") || name.ends_with(".jpg") || name.ends_with(".jpeg"))
            {
                return Some(name.to_string());
            }
        }
    }

    None
}

fn extract_thumbnail_target_from_rels(xml: &str) -> Option<String> {
    let mut reader = XmlReader::from_str(xml);
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e))
                if e.name().as_ref() == b"Relationship" =>
            {
                let mut is_thumb = false;
                let mut target = None;

                for attr in e.attributes().flatten() {
                    match attr.key.as_ref() {
                        b"Type" => {
                            let val = String::from_utf8_lossy(&attr.value);
                            if val.contains("thumbnail") {
                                is_thumb = true;
                            }
                        }
                        b"Target" => {
                            target = Some(String::from_utf8_lossy(&attr.value).to_string());
                        }
                        _ => {}
                    }
                }

                if is_thumb && target.is_some() {
                    return target;
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

pub fn parse_model_xml(xml: &str) -> Result<Mesh> {
    let mut reader = XmlReader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut buf = Vec::new();

    let mut objects: HashMap<u32, Mesh> = HashMap::new();
    let mut current_object_id: Option<u32> = None;
    let mut current_mesh = Mesh::new();
    let mut build_items: Vec<u32> = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.name().as_ref() {
                b"object" => {
                    let mut id = None;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"id" {
                            if let Ok(id_val) = String::from_utf8_lossy(&attr.value).parse::<u32>()
                            {
                                id = Some(id_val);
                            }
                        }
                    }
                    current_object_id = id;
                    current_mesh = Mesh::new();
                }
                _ => {}
            },
            Ok(Event::Empty(ref e)) => match e.name().as_ref() {
                b"vertex" => {
                    let mut x = 0.0f32;
                    let mut y = 0.0f32;
                    let mut z = 0.0f32;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"x" => {
                                x = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0.0);
                            }
                            b"y" => {
                                y = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0.0);
                            }
                            b"z" => {
                                z = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0.0);
                            }
                            _ => {}
                        }
                    }
                    current_mesh.add_vertex(x, y, z);
                }
                b"triangle" => {
                    let mut v1 = 0u32;
                    let mut v2 = 0u32;
                    let mut v3 = 0u32;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"v1" => {
                                v1 = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0);
                            }
                            b"v2" => {
                                v2 = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0);
                            }
                            b"v3" => {
                                v3 = String::from_utf8_lossy(&attr.value).parse().unwrap_or(0);
                            }
                            _ => {}
                        }
                    }
                    current_mesh.add_triangle(v1, v2, v3);
                }
                b"item" => {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"objectid" {
                            if let Ok(id_val) = String::from_utf8_lossy(&attr.value).parse::<u32>()
                            {
                                build_items.push(id_val);
                            }
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == b"object" {
                    if let Some(id) = current_object_id {
                        objects.insert(id, std::mem::take(&mut current_mesh));
                    }
                    current_object_id = None;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(Error::ThreeMf(format!("Error parsing 3D model XML: {}", e))),
            _ => {}
        }
        buf.clear();
    }

    if let Some(id) = current_object_id {
        objects.insert(id, current_mesh);
    }

    let mut combined_mesh = Mesh::new();

    let object_ids_to_merge: Vec<u32> = if !build_items.is_empty() {
        build_items
    } else {
        let mut ids: Vec<u32> = objects.keys().copied().collect();
        ids.sort_unstable();
        ids
    };

    for id in object_ids_to_merge {
        if let Some(mesh) = objects.get(&id) {
            let base_vertex = combined_mesh.vertex_count() as u32;
            for v in &mesh.vertices {
                combined_mesh.add_vertex(v.x, v.y, v.z);
            }
            for t in &mesh.triangles {
                combined_mesh.add_triangle(
                    t.v1 + base_vertex,
                    t.v2 + base_vertex,
                    t.v3 + base_vertex,
                );
            }
        }
    }

    Ok(combined_mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_3mf_opc_structure() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 10.0, 0.0);
        mesh.add_triangle(v0, v1, v2);

        let bytes = write_3mf_to_bytes(&mesh).expect("Should write 3MF to bytes");
        assert!(!bytes.is_empty());

        let cursor = Cursor::new(bytes);
        let mut archive = ZipArchive::new(cursor).expect("Should open valid zip archive");

        assert!(archive.by_name("[Content_Types].xml").is_ok());
        assert!(archive.by_name("_rels/.rels").is_ok());

        let mut model_file = archive
            .by_name("3D/3dmodel.model")
            .expect("3D/3dmodel.model must exist");
        let mut model_content = String::new();
        model_file.read_to_string(&mut model_content).unwrap();

        assert!(model_content.contains("<model unit=\"millimeter\""));
        assert!(model_content.contains("<vertex x=\"0\" y=\"0\" z=\"0\"/>"));
        assert!(model_content.contains("<vertex x=\"10\" y=\"0\" z=\"0\"/>"));
        assert!(model_content.contains("<triangle v1=\"0\" v2=\"1\" v3=\"2\"/>"));
        assert!(model_content.contains("<item objectid=\"1\"/>"));
    }

    #[test]
    fn test_corrupt_3mf_returns_error() {
        let corrupt_bytes = b"not a valid zip file";
        let res = read_3mf_from_bytes(corrupt_bytes);
        assert!(res.is_err());
        let err = format!("{}", res.unwrap_err());
        assert!(err.contains("corrupted") || err.contains("Invalid"));
    }

    #[test]
    fn test_read_3mf_mesh_xml() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="0.0" y="0.0" z="0.0"/>
          <vertex x="1.0" y="0.0" z="0.0"/>
          <vertex x="0.0" y="1.0" z="0.0"/>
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

        let mesh = parse_model_xml(xml).expect("Should parse 3D model XML");
        assert_eq!(mesh.vertex_count(), 3);
        assert_eq!(mesh.triangle_count(), 1);
        assert_eq!(mesh.triangles[0].indices(), [0, 1, 2]);
    }

    #[test]
    fn test_read_multi_object_3mf() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<model unit="millimeter" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="10" type="model">
      <mesh>
        <vertices>
          <vertex x="0.0" y="0.0" z="0.0"/>
          <vertex x="1.0" y="0.0" z="0.0"/>
          <vertex x="0.0" y="1.0" z="0.0"/>
        </vertices>
        <triangles>
          <triangle v1="0" v2="1" v3="2"/>
        </triangles>
      </mesh>
    </object>
    <object id="20" type="model">
      <mesh>
        <vertices>
          <vertex x="5.0" y="5.0" z="5.0"/>
          <vertex x="6.0" y="5.0" z="5.0"/>
          <vertex x="5.0" y="6.0" z="5.0"/>
        </vertices>
        <triangles>
          <triangle v1="0" v2="1" v3="2"/>
        </triangles>
      </mesh>
    </object>
  </resources>
  <build>
    <item objectid="10"/>
    <item objectid="20"/>
  </build>
</model>"#;

        let mesh = parse_model_xml(xml).expect("Should parse multi-object XML");
        assert_eq!(mesh.vertex_count(), 6);
        assert_eq!(mesh.triangle_count(), 2);
        // Second triangle should have offset vertex indices (3, 4, 5)
        assert_eq!(mesh.triangles[0].indices(), [0, 1, 2]);
        assert_eq!(mesh.triangles[1].indices(), [3, 4, 5]);
    }

    #[test]
    fn test_roundtrip_write_read_3mf() {
        let mut orig_mesh = Mesh::new();
        let v0 = orig_mesh.add_vertex(1.0, 2.0, 3.0);
        let v1 = orig_mesh.add_vertex(4.0, 5.0, 6.0);
        let v2 = orig_mesh.add_vertex(7.0, 8.0, 9.0);
        orig_mesh.add_triangle(v0, v1, v2);

        let bytes = write_3mf_to_bytes(&orig_mesh).expect("Write to bytes");
        let parsed_mesh = read_3mf_from_bytes(&bytes).expect("Read from bytes");

        assert_eq!(parsed_mesh.vertex_count(), 3);
        assert_eq!(parsed_mesh.triangle_count(), 1);
        assert_eq!(parsed_mesh.vertices[0], orig_mesh.vertices[0]);
        assert_eq!(parsed_mesh.vertices[1], orig_mesh.vertices[1]);
        assert_eq!(parsed_mesh.vertices[2], orig_mesh.vertices[2]);
        assert_eq!(parsed_mesh.triangles[0], orig_mesh.triangles[0]);
    }

    #[test]
    fn test_roundtrip_write_read_3mf_with_thumbnail() {
        let mut orig_mesh = Mesh::new();
        let v0 = orig_mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = orig_mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = orig_mesh.add_vertex(0.0, 1.0, 0.0);
        orig_mesh.add_triangle(v0, v1, v2);

        let fake_thumbnail = b"FAKE_PNG_THUMBNAIL_BYTES_12345";
        let bytes = write_3mf_to_bytes_with_thumbnail(&orig_mesh, Some(fake_thumbnail))
            .expect("Write 3MF with thumbnail");

        let (parsed_mesh, parsed_thumb) =
            read_3mf_from_bytes_with_thumbnail(&bytes).expect("Read 3MF with thumbnail");

        assert_eq!(parsed_mesh.vertex_count(), 3);
        assert_eq!(parsed_mesh.triangle_count(), 1);
        assert_eq!(parsed_thumb.as_deref(), Some(fake_thumbnail.as_slice()));

        // Also test write without thumbnail
        let bytes_no_thumb = write_3mf_to_bytes_with_thumbnail(&orig_mesh, None)
            .expect("Write 3MF without thumbnail");
        let (_, no_thumb) =
            read_3mf_from_bytes_with_thumbnail(&bytes_no_thumb).expect("Read 3MF without thumbnail");
        assert!(no_thumb.is_none());
    }
}
