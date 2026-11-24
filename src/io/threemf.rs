use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::fs::File;
use std::io::{Cursor, Read, Seek, Write};
use std::path::Path;

use rayon::prelude::*;

use quick_xml::Reader as XmlReader;
use quick_xml::events::Event;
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

pub fn write_3mf_to_bytes_with_thumbnail(mesh: &Mesh, thumbnail: Option<&[u8]>) -> Result<Vec<u8>> {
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
                let _ = writeln!(
                    buf,
                    "          <vertex x=\"{}\" y=\"{}\" z=\"{}\"/>",
                    v.x, v.y, v.z
                );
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
                let _ = writeln!(
                    buf,
                    "          <triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>",
                    t.v1, t.v2, t.v3
                );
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

fn normalize_zip_path(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches('/').to_string()
}

fn find_archive_entry<R: Read + Seek>(archive: &mut ZipArchive<R>, target: &str) -> Option<String> {
    let norm_target = normalize_zip_path(target);
    if archive.by_name(target).is_ok() {
        return Some(target.to_string());
    }
    if archive.by_name(&norm_target).is_ok() {
        return Some(norm_target);
    }
    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name();
            if normalize_zip_path(name).eq_ignore_ascii_case(&norm_target) {
                return Some(name.to_string());
            }
        }
    }
    None
}

fn locate_model_path<R: Read + Seek>(archive: &mut ZipArchive<R>) -> Result<String> {
    let target_opt = if let Some(rels_name) = find_archive_entry(archive, "_rels/.rels") {
        if let Ok(mut rels_file) = archive.by_name(&rels_name) {
            let mut rels_xml = String::new();
            if rels_file.read_to_string(&mut rels_xml).is_ok() {
                extract_model_target_from_rels(&rels_xml)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    if let Some(target) = target_opt {
        if let Some(found) = find_archive_entry(archive, &target) {
            return Ok(found);
        }
    }

    if let Some(found) = find_archive_entry(archive, "3D/3dmodel.model") {
        return Ok(found);
    }

    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name().to_string();
            let norm = normalize_zip_path(&name);
            if norm.ends_with(".model") {
                return Ok(name);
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
                if e.local_name().as_ref() == b"Relationship" =>
            {
                let mut is_model = false;
                let mut target = None;

                for attr in e.attributes().flatten() {
                    let key = attr.key.local_name();
                    match key.as_ref() {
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
    let target_opt = if let Some(rels_name) = find_archive_entry(archive, "_rels/.rels") {
        if let Ok(mut rels_file) = archive.by_name(&rels_name) {
            let mut rels_xml = String::new();
            if rels_file.read_to_string(&mut rels_xml).is_ok() {
                extract_thumbnail_target_from_rels(&rels_xml)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    if let Some(target) = target_opt {
        if let Some(found) = find_archive_entry(archive, &target) {
            return Some(found);
        }
    }

    if let Some(found) = find_archive_entry(archive, "Metadata/thumbnail.png") {
        return Some(found);
    }
    if let Some(found) = find_archive_entry(archive, "Metadata/thumbnail.jpg") {
        return Some(found);
    }

    for i in 0..archive.len() {
        if let Ok(file) = archive.by_index(i) {
            let name = file.name().to_string();
            let norm = normalize_zip_path(&name);
            if norm.starts_with("Metadata/")
                && (norm.ends_with(".png") || norm.ends_with(".jpg") || norm.ends_with(".jpeg"))
            {
                return Some(name);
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
                if e.local_name().as_ref() == b"Relationship" =>
            {
                let mut is_thumb = false;
                let mut target = None;

                for attr in e.attributes().flatten() {
                    let key = attr.key.local_name();
                    match key.as_ref() {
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

/// Parse a 3MF 4x3 row-major affine transformation matrix consisting of 12 space-delimited floats:
/// `m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32`
pub fn parse_transform_matrix(s: &str) -> Option<[f32; 12]> {
    let mut parts = s.split_whitespace();
    let mut mat = [0.0f32; 12];
    for val in mat.iter_mut() {
        *val = parts.next()?.parse().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    Some(mat)
}

/// Applies a 3MF 4x3 affine transform matrix to a 3D coordinate (x, y, z):
/// [x', y', z', 1] = [x, y, z, 1] * M
pub fn apply_transform(x: f32, y: f32, z: f32, m: &[f32; 12]) -> (f32, f32, f32) {
    let x_prime = x * m[0] + y * m[3] + z * m[6] + m[9];
    let y_prime = x * m[1] + y * m[4] + z * m[7] + m[10];
    let z_prime = x * m[2] + y * m[5] + z * m[8] + m[11];
    (x_prime, y_prime, z_prime)
}

#[derive(Debug, Clone, Default)]
struct ComponentRef {
    object_id: u32,
    transform: Option<[f32; 12]>,
}

#[derive(Debug, Clone, Default)]
struct RawObject {
    mesh: Mesh,
    components: Vec<ComponentRef>,
}

#[derive(Debug, Clone)]
struct BuildItem {
    object_id: u32,
    transform: Option<[f32; 12]>,
}

fn resolve_object_mesh(
    object_id: u32,
    objects: &HashMap<u32, RawObject>,
    visiting: &mut std::collections::HashSet<u32>,
    depth: usize,
) -> Mesh {
    if depth > 32 || visiting.contains(&object_id) {
        return Mesh::new();
    }
    visiting.insert(object_id);

    let mut result = Mesh::new();
    if let Some(raw) = objects.get(&object_id) {
        // 1. Direct mesh geometry
        if raw.mesh.triangle_count() > 0 {
            let base_vertex = result.vertex_count() as u32;
            for v in &raw.mesh.vertices {
                result.add_vertex(v.x, v.y, v.z);
            }
            for t in &raw.mesh.triangles {
                result.add_triangle(t.v1 + base_vertex, t.v2 + base_vertex, t.v3 + base_vertex);
            }
        }

        // 2. Child components
        for comp in &raw.components {
            let child_mesh = resolve_object_mesh(comp.object_id, objects, visiting, depth + 1);
            let base_vertex = result.vertex_count() as u32;
            for v in &child_mesh.vertices {
                let (x, y, z) = if let Some(ref m) = comp.transform {
                    apply_transform(v.x, v.y, v.z, m)
                } else {
                    (v.x, v.y, v.z)
                };
                result.add_vertex(x, y, z);
            }
            for t in &child_mesh.triangles {
                result.add_triangle(t.v1 + base_vertex, t.v2 + base_vertex, t.v3 + base_vertex);
            }
        }
    }

    visiting.remove(&object_id);
    result
}

fn parse_vertex_from_event(e: &quick_xml::events::BytesStart) -> Result<(f32, f32, f32)> {
    let mut x: Option<f32> = None;
    let mut y: Option<f32> = None;
    let mut z: Option<f32> = None;
    for attr in e.attributes().flatten() {
        match attr.key.local_name().as_ref() {
            b"x" => x = String::from_utf8_lossy(&attr.value).parse().ok(),
            b"y" => y = String::from_utf8_lossy(&attr.value).parse().ok(),
            b"z" => z = String::from_utf8_lossy(&attr.value).parse().ok(),
            _ => {}
        }
    }
    let (vx, vy, vz) = (x.unwrap_or(0.0), y.unwrap_or(0.0), z.unwrap_or(0.0));
    if !vx.is_finite() || !vy.is_finite() || !vz.is_finite() {
        return Err(Error::ThreeMf(
            "Vertex contains non-finite coordinates".to_string(),
        ));
    }
    Ok((vx, vy, vz))
}

fn parse_triangle_from_event(
    e: &quick_xml::events::BytesStart,
    num_vertices: usize,
) -> Result<(u32, u32, u32)> {
    let mut v1: Option<u32> = None;
    let mut v2: Option<u32> = None;
    let mut v3: Option<u32> = None;
    for attr in e.attributes().flatten() {
        match attr.key.local_name().as_ref() {
            b"v1" => v1 = String::from_utf8_lossy(&attr.value).parse().ok(),
            b"v2" => v2 = String::from_utf8_lossy(&attr.value).parse().ok(),
            b"v3" => v3 = String::from_utf8_lossy(&attr.value).parse().ok(),
            _ => {}
        }
    }
    let (v1, v2, v3) = match (v1, v2, v3) {
        (Some(a), Some(b), Some(c)) => (a, b, c),
        _ => {
            return Err(Error::ThreeMf(
                "Triangle element missing v1, v2, or v3 attribute".to_string(),
            ));
        }
    };

    let n = num_vertices as u32;
    if v1 >= n || v2 >= n || v3 >= n {
        return Err(Error::ThreeMf(format!(
            "Triangle references out-of-bounds vertex index ({}, {}, {}) with only {} vertices in object",
            v1, v2, v3, n
        )));
    }
    Ok((v1, v2, v3))
}

fn parse_component_from_event(e: &quick_xml::events::BytesStart) -> Option<ComponentRef> {
    let mut comp_obj_id = None;
    let mut comp_transform = None;
    for attr in e.attributes().flatten() {
        match attr.key.local_name().as_ref() {
            b"objectid" => {
                if let Ok(val) = String::from_utf8_lossy(&attr.value).parse::<u32>() {
                    comp_obj_id = Some(val);
                }
            }
            b"transform" => {
                let s = String::from_utf8_lossy(&attr.value);
                comp_transform = parse_transform_matrix(&s);
            }
            _ => {}
        }
    }
    comp_obj_id.map(|object_id| ComponentRef {
        object_id,
        transform: comp_transform,
    })
}

fn parse_item_from_event(e: &quick_xml::events::BytesStart) -> Option<BuildItem> {
    let mut item_obj_id = None;
    let mut item_transform = None;
    for attr in e.attributes().flatten() {
        match attr.key.local_name().as_ref() {
            b"objectid" => {
                if let Ok(val) = String::from_utf8_lossy(&attr.value).parse::<u32>() {
                    item_obj_id = Some(val);
                }
            }
            b"transform" => {
                let s = String::from_utf8_lossy(&attr.value);
                item_transform = parse_transform_matrix(&s);
            }
            _ => {}
        }
    }
    item_obj_id.map(|object_id| BuildItem {
        object_id,
        transform: item_transform,
    })
}

pub fn parse_model_xml(xml: &str) -> Result<Mesh> {
    let mut reader = XmlReader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut buf = Vec::new();

    let mut objects: HashMap<u32, RawObject> = HashMap::new();
    let mut current_object_id: Option<u32> = None;
    let mut current_raw_object = RawObject::default();
    let mut build_items: Vec<BuildItem> = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => match e.local_name().as_ref() {
                b"object" => {
                    if let Some(id) = current_object_id {
                        objects.insert(id, std::mem::take(&mut current_raw_object));
                    }
                    let mut id = None;
                    for attr in e.attributes().flatten() {
                        if attr.key.local_name().as_ref() == b"id" {
                            if let Ok(id_val) = String::from_utf8_lossy(&attr.value).parse::<u32>()
                            {
                                id = Some(id_val);
                            }
                        }
                    }
                    current_object_id = id;
                    current_raw_object = RawObject::default();
                }
                b"vertex" => {
                    let (vx, vy, vz) = parse_vertex_from_event(e)?;
                    current_raw_object.mesh.add_vertex(vx, vy, vz);
                }
                b"triangle" => {
                    let (v1, v2, v3) =
                        parse_triangle_from_event(e, current_raw_object.mesh.vertex_count())?;
                    current_raw_object.mesh.add_triangle(v1, v2, v3);
                }
                b"component" => {
                    if let Some(comp) = parse_component_from_event(e) {
                        current_raw_object.components.push(comp);
                    }
                }
                b"item" => {
                    if let Some(item) = parse_item_from_event(e) {
                        build_items.push(item);
                    }
                }
                _ => {}
            },
            Ok(Event::End(ref e)) => {
                if e.local_name().as_ref() == b"object" {
                    if let Some(id) = current_object_id {
                        objects.insert(id, std::mem::take(&mut current_raw_object));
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
        objects.insert(id, current_raw_object);
    }

    let mut combined_mesh = Mesh::new();
    let mut visiting = std::collections::HashSet::new();

    if !build_items.is_empty() {
        for item in &build_items {
            let item_mesh = resolve_object_mesh(item.object_id, &objects, &mut visiting, 0);
            let base_vertex = combined_mesh.vertex_count() as u32;
            for v in &item_mesh.vertices {
                let (x, y, z) = if let Some(ref m) = item.transform {
                    apply_transform(v.x, v.y, v.z, m)
                } else {
                    (v.x, v.y, v.z)
                };
                combined_mesh.add_vertex(x, y, z);
            }
            for t in &item_mesh.triangles {
                combined_mesh.add_triangle(
                    t.v1 + base_vertex,
                    t.v2 + base_vertex,
                    t.v3 + base_vertex,
                );
            }
        }
    } else {
        let mut component_targets = std::collections::HashSet::new();
        for obj in objects.values() {
            for c in &obj.components {
                component_targets.insert(c.object_id);
            }
        }
        let mut root_ids: Vec<u32> = objects
            .keys()
            .filter(|id| !component_targets.contains(id))
            .copied()
            .collect();
        if root_ids.is_empty() {
            root_ids = objects.keys().copied().collect();
        }
        root_ids.sort_unstable();

        for id in root_ids {
            let obj_mesh = resolve_object_mesh(id, &objects, &mut visiting, 0);
            let base_vertex = combined_mesh.vertex_count() as u32;
            for v in &obj_mesh.vertices {
                combined_mesh.add_vertex(v.x, v.y, v.z);
            }
            for t in &obj_mesh.triangles {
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
        let (_, no_thumb) = read_3mf_from_bytes_with_thumbnail(&bytes_no_thumb)
            .expect("Read 3MF without thumbnail");
        assert!(no_thumb.is_none());
    }

    #[test]
    fn test_affine_transform_parsing_and_application() {
        // Identity
        let id_str = "1 0 0 0 1 0 0 0 1 0 0 0";
        let id_mat = parse_transform_matrix(id_str).expect("Valid matrix");
        assert_eq!(apply_transform(1.0, 2.0, 3.0, &id_mat), (1.0, 2.0, 3.0));

        // Translation
        let trans_str = "1 0 0 0 1 0 0 0 1 10.0 -5.0 2.5";
        let trans_mat = parse_transform_matrix(trans_str).expect("Valid matrix");
        assert_eq!(
            apply_transform(1.0, 2.0, 3.0, &trans_mat),
            (11.0, -3.0, 5.5)
        );

        // Scaling (2x along X, 3x along Y, 0.5x along Z)
        let scale_str = "2 0 0 0 3 0 0 0 0.5 0 0 0";
        let scale_mat = parse_transform_matrix(scale_str).expect("Valid matrix");
        assert_eq!(apply_transform(2.0, 4.0, 6.0, &scale_mat), (4.0, 12.0, 3.0));

        // 90 deg rotation around Z: x' = -y, y' = x
        // cos(90) = 0, sin(90) = 1
        // [ 0 1 0 ]
        // [-1 0 0 ]
        // [ 0 0 1 ]
        // [ 0 0 0 ]
        let rot_z_str = "0 1 0 -1 0 0 0 0 1 0 0 0";
        let rot_z_mat = parse_transform_matrix(rot_z_str).expect("Valid matrix");
        let (rx, ry, rz) = apply_transform(1.0, 0.0, 5.0, &rot_z_mat);
        assert!((rx - 0.0).abs() < 1e-6);
        assert!((ry - 1.0).abs() < 1e-6);
        assert!((rz - 5.0).abs() < 1e-6);

        // Invalid matrix string
        assert!(parse_transform_matrix("1 0 0").is_none());
        assert!(parse_transform_matrix("1 0 0 0 1 0 0 0 1 0 0 foo").is_none());
    }

    #[test]
    fn test_parse_model_xml_with_components_and_transforms() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <!-- Object 1: Direct mesh (single triangle) -->
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="0.0" y="0.0" z="0.0" />
          <vertex x="1.0" y="0.0" z="0.0" />
          <vertex x="0.0" y="1.0" z="0.0" />
        </vertices>
        <triangles>
          <triangle v1="0" v2="1" v3="2" />
        </triangles>
      </mesh>
    </object>
    <!-- Object 2: Assembly component referencing Object 1 with translation X+10 -->
    <object id="2" type="model">
      <components>
        <component objectid="1" transform="1 0 0 0 1 0 0 0 1 10.0 0.0 0.0" />
      </components>
    </object>
  </resources>
  <build>
    <!-- Build item instantiating Object 2 with translation Y+20 -->
    <item objectid="2" transform="1 0 0 0 1 0 0 0 1 0.0 20.0 0.0" />
  </build>
</model>"#;

        let mesh = parse_model_xml(xml).expect("Should parse component-based 3MF XML");
        assert_eq!(mesh.vertex_count(), 3);
        assert_eq!(mesh.triangle_count(), 1);

        // First vertex (0, 0, 0) translated by component (10, 0, 0) then item (0, 20, 0) -> (10, 20, 0)
        assert!((mesh.vertices[0].x - 10.0).abs() < 1e-4);
        assert!((mesh.vertices[0].y - 20.0).abs() < 1e-4);
        assert!((mesh.vertices[0].z - 0.0).abs() < 1e-4);
    }

    #[test]
    fn test_parse_model_xml_namespaced_and_non_self_closing() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<m:model xmlns:m="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <m:resources>
    <m:object id="1" type="model">
      <m:mesh>
        <m:vertices>
          <m:vertex x="0.0" y="0.0" z="0.0"></m:vertex>
          <m:vertex x="1.0" y="0.0" z="0.0"></m:vertex>
          <m:vertex x="0.0" y="1.0" z="0.0"></m:vertex>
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

        let mesh =
            parse_model_xml(xml).expect("Should parse namespaced and non-self-closing 3MF XML");
        assert_eq!(mesh.vertex_count(), 3);
        assert_eq!(mesh.triangle_count(), 1);
    }

    #[test]
    fn test_parse_model_xml_rejects_out_of_bounds_triangle_indices() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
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
          <triangle v1="0" v2="99" v3="2" />
        </triangles>
      </mesh>
    </object>
  </resources>
  <build>
    <item objectid="1" />
  </build>
</model>"#;

        let res = parse_model_xml(xml);
        assert!(
            res.is_err(),
            "Should reject triangle with out-of-bounds index 99"
        );
        let err_msg = format!("{}", res.unwrap_err());
        assert!(err_msg.contains("out-of-bounds"));
    }

    #[test]
    fn test_3mf_windows_backslash_paths() {
        use zip::write::SimpleFileOptions;

        let mut buf = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            let options =
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

            // Windows-style backslashes in ZIP entries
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
            zip.write_all(b"fake_thumbnail_bytes").unwrap();

            zip.finish().unwrap();
        }

        let zip_bytes = buf.into_inner();
        let (mesh, thumb) = read_3mf_from_bytes_with_thumbnail(&zip_bytes)
            .expect("Should load 3MF with Windows-style backslash paths");

        assert_eq!(mesh.vertex_count(), 3);
        assert_eq!(mesh.triangle_count(), 1);
        assert_eq!(thumb, Some(b"fake_thumbnail_bytes".to_vec()));
    }

    #[test]
    fn test_resolve_object_cycle_and_depth_guard() {
        // Direct cycle (1 -> 1) and indirect cycle (1 -> 2 -> 1)
        let xml_cycles = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="0" y="0" z="0"/>
          <vertex x="1" y="0" z="0"/>
          <vertex x="0" y="1" z="0"/>
        </vertices>
        <triangles><triangle v1="0" v2="1" v3="2"/></triangles>
      </mesh>
      <components>
        <component objectid="1"/>
        <component objectid="2"/>
      </components>
    </object>
    <object id="2" type="model">
      <components>
        <component objectid="1"/>
        <component objectid="999"/>
      </components>
    </object>
  </resources>
  <build>
    <item objectid="1"/>
  </build>
</model>"#;
        let mesh =
            parse_model_xml(xml_cycles).expect("Cycles must terminate without stack overflow");
        // Direct triangle on object 1 is preserved; back-edges stop cleanly
        assert_eq!(mesh.triangle_count(), 1);

        // Depth > 32 chain (35 -> 34 -> ... -> 1)
        let mut deep_xml = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?><model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02"><resources>"#,
        );
        deep_xml.push_str(
            r#"<object id="1" type="model"><mesh><vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices><triangles><triangle v1="0" v2="1" v3="2"/></triangles></mesh></object>"#,
        );
        for id in 2..=36 {
            deep_xml.push_str(&format!(
                r#"<object id="{}" type="model"><components><component objectid="{}"/></components></object>"#,
                id,
                id - 1
            ));
        }
        deep_xml.push_str(r#"</resources><build><item objectid="36"/></build></model>"#);

        let deep_mesh = parse_model_xml(&deep_xml).expect("Deep chain > 32 must terminate safely");
        assert_eq!(deep_mesh.triangle_count(), 0);
    }

    #[test]
    fn test_parse_model_xml_3_level_assembly_and_hybrid_object() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="1" y="0" z="0"/>
          <vertex x="2" y="0" z="0"/>
          <vertex x="1" y="1" z="0"/>
        </vertices>
        <triangles><triangle v1="0" v2="1" v3="2"/></triangles>
      </mesh>
    </object>
    <object id="2" type="model">
      <mesh>
        <vertices>
          <vertex x="0" y="0" z="0"/>
          <vertex x="1" y="0" z="0"/>
          <vertex x="0" y="1" z="0"/>
        </vertices>
        <triangles><triangle v1="0" v2="1" v3="2"/></triangles>
      </mesh>
      <components>
        <!-- Scale 2x + translate +10 in X -->
        <component objectid="1" transform="2 0 0 0 2 0 0 0 2 10 0 0"/>
      </components>
    </object>
    <object id="3" type="model">
      <components>
        <!-- Rotate 90 deg around Z: (x, y, z) -> (-y, x, z) -->
        <component objectid="2" transform="0 1 0 -1 0 0 0 0 1 0 0 0"/>
      </components>
    </object>
  </resources>
  <build>
    <!-- Translate +5 in Z -->
    <item objectid="3" transform="1 0 0 0 1 0 0 0 1 0 0 5"/>
  </build>
</model>"#;

        let mesh = parse_model_xml(xml).expect("3-level hybrid assembly should parse");
        assert_eq!(mesh.triangle_count(), 2);
        assert_eq!(mesh.vertex_count(), 6);

        // Object 2's direct vertex (0,0,0) -> rot -> (0,0,0) -> item trans -> (0,0,5)
        assert!((mesh.vertices[0].z - 5.0).abs() < 1e-4);
        // Object 1's vertex (1,0,0) -> comp2 (12,0,0) -> rotZ (0,12,0) -> item (0,12,5)
        assert!((mesh.vertices[3].x - 0.0).abs() < 1e-4);
        assert!((mesh.vertices[3].y - 12.0).abs() < 1e-4);
        assert!((mesh.vertices[3].z - 5.0).abs() < 1e-4);
    }

    #[test]
    fn test_parse_model_xml_fallback_without_build_section() {
        let xml_no_build = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices>
          <vertex x="0" y="0" z="0"/>
          <vertex x="1" y="0" z="0"/>
          <vertex x="0" y="1" z="0"/>
        </vertices>
        <triangles><triangle v1="0" v2="1" v3="2"/></triangles>
      </mesh>
    </object>
    <object id="2" type="model">
      <components>
        <component objectid="1" transform="1 0 0 0 1 0 0 0 1 10 0 0"/>
      </components>
    </object>
  </resources>
</model>"#;
        let mesh =
            parse_model_xml(xml_no_build).expect("Should resolve root object without <build>");
        // Only root object 2 is resolved (not object 1 twice)
        assert_eq!(mesh.triangle_count(), 1);
        assert!((mesh.vertices[0].x - 10.0).abs() < 1e-4);

        // Fallback when all objects are component targets (mutual reference, no <build>)
        let xml_mutual = r#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources>
    <object id="1" type="model">
      <mesh>
        <vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices>
        <triangles><triangle v1="0" v2="1" v3="2"/></triangles>
      </mesh>
      <components><component objectid="2"/></components>
    </object>
    <object id="2" type="model">
      <components><component objectid="1"/></components>
    </object>
  </resources>
</model>"#;
        let mutual_mesh =
            parse_model_xml(xml_mutual).expect("Mutual reference without <build> should not hang");
        assert!(mutual_mesh.triangle_count() >= 1);
    }

    #[test]
    fn test_parse_model_xml_error_cases() {
        // Non-finite vertex coordinate
        let nan_xml = r#"<model><resources><object id="1"><mesh><vertices><vertex x="NaN" y="0" z="0"/></vertices></mesh></object></resources></model>"#;
        assert!(parse_model_xml(nan_xml).is_err());

        let inf_xml = r#"<model><resources><object id="1"><mesh><vertices><vertex x="0" y="inf" z="0"/></vertices></mesh></object></resources></model>"#;
        assert!(parse_model_xml(inf_xml).is_err());

        // Missing triangle attribute
        let bad_tri_xml = r#"<model><resources><object id="1"><mesh><vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices><triangles><triangle v1="0" v2="1"/></triangles></mesh></object></resources></model>"#;
        assert!(parse_model_xml(bad_tri_xml).is_err());

        // Mismatched XML tags
        let bad_xml = r#"<model><resources></wrong></model>"#;
        assert!(parse_model_xml(bad_xml).is_err());

        // Transform matrix with 13 floats
        assert!(parse_transform_matrix("1 0 0 0 1 0 0 0 1 0 0 0 99").is_none());
    }

    #[test]
    fn test_archive_custom_rels_and_fallbacks() {
        use crate::test_helpers::make_3mf_zip_bytes;

        let simple_model: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<model xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">
  <resources><object id="1" type="model"><mesh>
    <vertices><vertex x="0" y="0" z="0"/><vertex x="1" y="0" z="0"/><vertex x="0" y="1" z="0"/></vertices>
    <triangles><triangle v1="0" v2="1" v3="2"/></triangles>
  </mesh></object></resources>
  <build><item objectid="1"/></build>
</model>"#;

        // 1. Custom model and thumbnail paths via _rels/.rels
        let custom_rels: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/Parts/custom.model" Id="r0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
  <Relationship Target="/Images/custom_thumb.png" Id="r1" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail"/>
</Relationships>"#;
        let zip1 = make_3mf_zip_bytes(&[
            ("_rels/.rels", custom_rels),
            ("Parts/custom.model", simple_model),
            ("Images/custom_thumb.png", b"CUSTOM_THUMB"),
        ]);
        let (m1, t1) = read_3mf_from_bytes_with_thumbnail(&zip1).unwrap();
        assert_eq!(m1.triangle_count(), 1);
        assert_eq!(t1.as_deref(), Some(b"CUSTOM_THUMB".as_slice()));

        // 2. Arbitrary .model path and Metadata/thumbnail.jpg fallback without _rels/.rels
        let zip2 = make_3mf_zip_bytes(&[
            ("Nested/part.model", simple_model),
            ("Metadata/thumbnail.jpg", b"JPG_THUMB"),
        ]);
        let (m2, t2) = read_3mf_from_bytes_with_thumbnail(&zip2).unwrap();
        assert_eq!(m2.triangle_count(), 1);
        assert_eq!(t2.as_deref(), Some(b"JPG_THUMB".as_slice()));

        // 3. Fallback Metadata/*.jpeg
        let zip3 = make_3mf_zip_bytes(&[
            ("3D/3dmodel.model", simple_model),
            ("Metadata/preview.jpeg", b"JPEG_THUMB"),
        ]);
        let (_, t3) = read_3mf_from_bytes_with_thumbnail(&zip3).unwrap();
        assert_eq!(t3.as_deref(), Some(b"JPEG_THUMB".as_slice()));

        // 4. Valid ZIP with no .model entry
        let empty_zip = make_3mf_zip_bytes(&[("readme.txt", b"hello")]);
        assert!(read_3mf_from_bytes(&empty_zip).is_err());
    }

    #[test]
    fn test_write_read_3mf_multi_chunk_determinism() {
        let mut mesh = Mesh::new();
        let n_tris = 25_000usize; // > CHUNK_SIZE (20_000)
        for i in 0..n_tris {
            let x = i as f32;
            let v0 = mesh.add_vertex(x, 0.0, 0.0);
            let v1 = mesh.add_vertex(x + 1.0, 0.0, 0.0);
            let v2 = mesh.add_vertex(x, 1.0, 0.0);
            mesh.add_triangle(v0, v1, v2);
        }

        let bytes = write_3mf_to_bytes(&mesh).unwrap();
        let reloaded = read_3mf_from_bytes(&bytes).unwrap();
        assert_eq!(reloaded.vertex_count(), n_tris * 3);
        assert_eq!(reloaded.triangle_count(), n_tris);
        assert_eq!(reloaded.vertices[20_000 * 3], mesh.vertices[20_000 * 3]);
        assert_eq!(reloaded.triangles[24_999], mesh.triangles[24_999]);
    }
}
