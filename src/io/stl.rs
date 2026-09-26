use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Read, Seek};
use std::path::Path;

use byteorder::{LittleEndian, ReadBytesExt};

use crate::error::{Error, Result};
use crate::mesh::Mesh;

pub fn read_stl_from_file<P: AsRef<Path>>(path: P) -> Result<Mesh> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    read_stl(&mut reader)
}

pub fn read_stl_from_bytes(bytes: &[u8]) -> Result<Mesh> {
    let mut cursor = Cursor::new(bytes);
    read_stl(&mut cursor)
}

pub fn read_stl<R: Read + Seek>(reader: &mut R) -> Result<Mesh> {
    if is_ascii(reader)? {
        read_ascii_stl(reader)
    } else {
        read_binary_stl(reader)
    }
}

fn is_ascii<R: Read + Seek>(reader: &mut R) -> Result<bool> {
    let file_len = reader.seek(std::io::SeekFrom::End(0))?;
    reader.seek(std::io::SeekFrom::Start(0))?;

    if file_len < 84 {
        // Less than 84 bytes cannot be a complete binary STL (80 header + 4 count).
        return Ok(true);
    }

    let mut header = [0u8; 84];
    reader.read_exact(&mut header)?;
    reader.seek(std::io::SeekFrom::Start(0))?;

    let starts_with_solid = header.starts_with(b"solid") || header.starts_with(b"SOLID");
    if !starts_with_solid {
        return Ok(false);
    }

    // It starts with "solid". Disambiguate:
    // If the file length matches exactly 84 + 50 * N, it is likely binary.
    let num_triangles = u32::from_le_bytes([header[80], header[81], header[82], header[83]]) as u64;
    let expected_len = 84 + 50 * num_triangles;

    if file_len == expected_len {
        Ok(false)
    } else {
        Ok(true)
    }
}

pub fn read_binary_stl<R: Read + Seek>(reader: &mut R) -> Result<Mesh> {
    reader.seek(std::io::SeekFrom::Start(0))?;

    let mut header = [0u8; 80];
    reader.read_exact(&mut header).map_err(|e| {
        Error::Stl(format!("Failed to read 80-byte binary STL header: {}", e))
    })?;

    let triangle_count = reader.read_u32::<LittleEndian>().map_err(|e| {
        Error::Stl(format!("Failed to read binary STL triangle count: {}", e))
    })?;

    // Check if file is truncated
    let current_pos = reader.stream_position()?;
    let end_pos = reader.seek(std::io::SeekFrom::End(0))?;
    let remaining_bytes = end_pos.saturating_sub(current_pos);
    let expected_bytes = (triangle_count as u64) * 50;

    if remaining_bytes < expected_bytes {
        return Err(Error::Stl(format!(
            "Binary STL file truncated: header declares {} triangles ({} bytes required), but only {} bytes remaining",
            triangle_count, expected_bytes, remaining_bytes
        )));
    }

    reader.seek(std::io::SeekFrom::Start(current_pos))?;

    let mut mesh = Mesh::new();
    mesh.vertices.reserve((triangle_count as usize) * 3);
    mesh.triangles.reserve(triangle_count as usize);

    for _ in 0..triangle_count {
        // Skip normal vector (3 * f32)
        let _nx = reader.read_f32::<LittleEndian>()?;
        let _ny = reader.read_f32::<LittleEndian>()?;
        let _nz = reader.read_f32::<LittleEndian>()?;

        // Read 3 vertices
        let v1x = reader.read_f32::<LittleEndian>()?;
        let v1y = reader.read_f32::<LittleEndian>()?;
        let v1z = reader.read_f32::<LittleEndian>()?;

        let v2x = reader.read_f32::<LittleEndian>()?;
        let v2y = reader.read_f32::<LittleEndian>()?;
        let v2z = reader.read_f32::<LittleEndian>()?;

        let v3x = reader.read_f32::<LittleEndian>()?;
        let v3y = reader.read_f32::<LittleEndian>()?;
        let v3z = reader.read_f32::<LittleEndian>()?;

        // Skip 2-byte attribute count
        let _attr = reader.read_u16::<LittleEndian>()?;

        let idx1 = mesh.add_vertex(v1x, v1y, v1z);
        let idx2 = mesh.add_vertex(v2x, v2y, v2z);
        let idx3 = mesh.add_vertex(v3x, v3y, v3z);

        mesh.add_triangle(idx1, idx2, idx3);
    }

    Ok(mesh)
}

pub fn read_ascii_stl<R: Read + Seek>(reader: &mut R) -> Result<Mesh> {
    reader.seek(std::io::SeekFrom::Start(0))?;
    let buf_reader = BufReader::new(reader);

    let mut mesh = Mesh::new();
    let mut current_triangle_verts: Vec<u32> = Vec::with_capacity(3);

    for line_res in buf_reader.lines() {
        let line = line_res?;
        let trimmed = line.trim();

        if trimmed.starts_with("vertex") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 4 {
                let x: f32 = parts[1].parse().map_err(|_| {
                    Error::Stl(format!("Invalid x coordinate in vertex line: '{}'", trimmed))
                })?;
                let y: f32 = parts[2].parse().map_err(|_| {
                    Error::Stl(format!("Invalid y coordinate in vertex line: '{}'", trimmed))
                })?;
                let z: f32 = parts[3].parse().map_err(|_| {
                    Error::Stl(format!("Invalid z coordinate in vertex line: '{}'", trimmed))
                })?;

                let idx = mesh.add_vertex(x, y, z);
                current_triangle_verts.push(idx);
            }
        } else if trimmed.starts_with("endfacet") {
            if current_triangle_verts.len() == 3 {
                mesh.add_triangle(
                    current_triangle_verts[0],
                    current_triangle_verts[1],
                    current_triangle_verts[2],
                );
            }
            current_triangle_verts.clear();
        }
    }

    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use byteorder::WriteBytesExt;

    fn create_synthetic_binary_stl(triangles: &[([f32; 3], [f32; 3], [f32; 3])]) -> Vec<u8> {
        let mut buf = Vec::new();
        // 80 bytes header
        buf.extend_from_slice(&[b' '; 80]);
        // Number of triangles
        buf.write_u32::<LittleEndian>(triangles.len() as u32).unwrap();

        for &(v1, v2, v3) in triangles {
            // Normal
            buf.write_f32::<LittleEndian>(0.0).unwrap();
            buf.write_f32::<LittleEndian>(0.0).unwrap();
            buf.write_f32::<LittleEndian>(1.0).unwrap();
            // Vertices
            buf.write_f32::<LittleEndian>(v1[0]).unwrap();
            buf.write_f32::<LittleEndian>(v1[1]).unwrap();
            buf.write_f32::<LittleEndian>(v1[2]).unwrap();

            buf.write_f32::<LittleEndian>(v2[0]).unwrap();
            buf.write_f32::<LittleEndian>(v2[1]).unwrap();
            buf.write_f32::<LittleEndian>(v2[2]).unwrap();

            buf.write_f32::<LittleEndian>(v3[0]).unwrap();
            buf.write_f32::<LittleEndian>(v3[1]).unwrap();
            buf.write_f32::<LittleEndian>(v3[2]).unwrap();

            // Attribute byte count
            buf.write_u16::<LittleEndian>(0).unwrap();
        }

        buf
    }

    #[test]
    fn test_binary_stl_parsing() {
        let tri1 = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let tri2 = ([1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
        let data = create_synthetic_binary_stl(&[tri1, tri2]);

        let mesh = read_stl_from_bytes(&data).expect("Should parse binary STL");
        assert_eq!(mesh.triangle_count(), 2);
        assert_eq!(mesh.vertex_count(), 6);
    }

    #[test]
    fn test_truncated_binary_stl_returns_error() {
        let tri = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let mut data = create_synthetic_binary_stl(&[tri]);
        data.truncate(data.len() - 10); // Remove 10 bytes

        let result = read_stl_from_bytes(&data);
        assert!(result.is_err(), "Truncated binary STL should return error");
        let err_msg = format!("{}", result.unwrap_err());
        assert!(err_msg.contains("truncated"));
    }

    #[test]
    fn test_ascii_stl_parsing() {
        let ascii_stl = r#"solid test_mesh
facet normal 0.0 0.0 1.0
  outer loop
    vertex 0.0 0.0 0.0
    vertex 2.0 0.0 0.0
    vertex 0.0 2.0 0.0
  endloop
endfacet
facet normal 0.0 0.0 1.0
  outer loop
    vertex 2.0 0.0 0.0
    vertex 2.0 2.0 0.0
    vertex 0.0 2.0 0.0
  endloop
endfacet
endsolid test_mesh
"#;

        let mesh = read_stl_from_bytes(ascii_stl.as_bytes()).expect("Should parse ASCII STL");
        assert_eq!(mesh.triangle_count(), 2);
        assert_eq!(mesh.vertex_count(), 6);
    }

    #[test]
    fn test_autodetect_ascii_vs_binary() {
        // Binary starting with non-solid
        let tri = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let bin_data = create_synthetic_binary_stl(&[tri]);
        let mesh_bin = read_stl_from_bytes(&bin_data).unwrap();
        assert_eq!(mesh_bin.triangle_count(), 1);

        // ASCII starting with solid
        let ascii_data = b"solid cube\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid cube\n";
        let mesh_ascii = read_stl_from_bytes(ascii_data).unwrap();
        assert_eq!(mesh_ascii.triangle_count(), 1);
    }
}
