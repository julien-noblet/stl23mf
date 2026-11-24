use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Read, Seek};
use std::path::Path;

use byteorder::{LittleEndian, ReadBytesExt};

use crate::error::{Error, Result};
use crate::mesh::{Mesh, Triangle, Vertex};
use rayon::prelude::*;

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

    // Check if the 80-byte header starts with "solid" (case-insensitive, ignoring leading whitespace)
    let header_text = &header[0..80];
    let trimmed_header: Vec<u8> = header_text
        .iter()
        .skip_while(|&&b| b.is_ascii_whitespace())
        .copied()
        .collect();
    let starts_with_solid =
        trimmed_header.len() >= 5 && trimmed_header[..5].eq_ignore_ascii_case(b"solid");

    if !starts_with_solid {
        reader.seek(std::io::SeekFrom::Start(0))?;
        return Ok(false);
    }

    // It starts with "solid". Disambiguate between binary STL with "solid" header vs genuine ASCII STL.
    let num_triangles = u32::from_le_bytes([header[80], header[81], header[82], header[83]]) as u64;
    let expected_len = 84 + 50 * num_triangles;

    if file_len == expected_len {
        reader.seek(std::io::SeekFrom::Start(0))?;
        return Ok(false);
    }

    // Inspect sample after 84-byte header: ASCII STL never contains null bytes
    let sample_len = ((file_len - 84).min(1024)) as usize;
    let mut sample = vec![0u8; sample_len];
    reader.read_exact(&mut sample)?;
    reader.seek(std::io::SeekFrom::Start(0))?;

    if sample.contains(&0u8) {
        return Ok(false);
    }

    // If file has enough bytes for declared binary triangles and contains non-ASCII control bytes, it is binary
    if file_len >= expected_len && num_triangles > 0 {
        let has_control_chars = sample
            .iter()
            .any(|&b| (b < 0x09) || (b > 0x0d && b < 0x20) || b > 0x7e);
        if has_control_chars {
            return Ok(false);
        }
    }

    Ok(true)
}

pub fn read_binary_stl<R: Read + Seek>(reader: &mut R) -> Result<Mesh> {
    reader.seek(std::io::SeekFrom::Start(0))?;

    let mut header = [0u8; 80];
    reader
        .read_exact(&mut header)
        .map_err(|e| Error::Stl(format!("Failed to read 80-byte binary STL header: {}", e)))?;

    let triangle_count = reader
        .read_u32::<LittleEndian>()
        .map_err(|e| Error::Stl(format!("Failed to read binary STL triangle count: {}", e)))?;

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

    let mut data = vec![0u8; expected_bytes as usize];
    reader
        .read_exact(&mut data)
        .map_err(|e| Error::Stl(format!("Failed to read binary STL triangle data: {}", e)))?;

    const CHUNK_SIZE_FACETS: usize = 4096;
    let chunk_size_bytes = CHUNK_SIZE_FACETS * 50;

    let chunks: Result<Vec<(Vec<Vertex>, Vec<Triangle>)>> = data
        .par_chunks(chunk_size_bytes)
        .enumerate()
        .map(|(chunk_idx, chunk_bytes)| {
            let n_triangles = chunk_bytes.len() / 50;
            let mut local_vertices = Vec::with_capacity(n_triangles * 3);
            let mut local_triangles = Vec::with_capacity(n_triangles);
            let base_vertex_idx = (chunk_idx * CHUNK_SIZE_FACETS * 3) as u32;

            for (t_local, facet_bytes) in chunk_bytes.chunks_exact(50).enumerate() {
                // Normal is at facet_bytes[0..12] (unused here)
                // Vertex 1: bytes 12..24
                let v1x = f32::from_le_bytes(facet_bytes[12..16].try_into().unwrap());
                let v1y = f32::from_le_bytes(facet_bytes[16..20].try_into().unwrap());
                let v1z = f32::from_le_bytes(facet_bytes[20..24].try_into().unwrap());

                // Vertex 2: bytes 24..36
                let v2x = f32::from_le_bytes(facet_bytes[24..28].try_into().unwrap());
                let v2y = f32::from_le_bytes(facet_bytes[28..32].try_into().unwrap());
                let v2z = f32::from_le_bytes(facet_bytes[32..36].try_into().unwrap());

                // Vertex 3: bytes 36..48
                let v3x = f32::from_le_bytes(facet_bytes[36..40].try_into().unwrap());
                let v3y = f32::from_le_bytes(facet_bytes[40..44].try_into().unwrap());
                let v3z = f32::from_le_bytes(facet_bytes[44..48].try_into().unwrap());

                if !v1x.is_finite()
                    || !v1y.is_finite()
                    || !v1z.is_finite()
                    || !v2x.is_finite()
                    || !v2y.is_finite()
                    || !v2z.is_finite()
                    || !v3x.is_finite()
                    || !v3y.is_finite()
                    || !v3z.is_finite()
                {
                    return Err(Error::Stl(
                        "Binary STL contains non-finite vertex coordinates (NaN or Infinity)"
                            .to_string(),
                    ));
                }

                let v_idx = base_vertex_idx + (t_local as u32) * 3;
                local_vertices.push(Vertex::new(v1x, v1y, v1z));
                local_vertices.push(Vertex::new(v2x, v2y, v2z));
                local_vertices.push(Vertex::new(v3x, v3y, v3z));

                local_triangles.push(Triangle::new(v_idx, v_idx + 1, v_idx + 2));
            }

            Ok((local_vertices, local_triangles))
        })
        .collect();

    let chunks = chunks?;

    let mut mesh = Mesh::new();
    mesh.vertices.reserve((triangle_count as usize) * 3);
    mesh.triangles.reserve(triangle_count as usize);

    for (v_part, t_part) in chunks {
        mesh.vertices.extend(v_part);
        mesh.triangles.extend(t_part);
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
        if trimmed.is_empty() {
            continue;
        }

        let mut parts = trimmed.split_whitespace();
        let first = match parts.next() {
            Some(tok) => tok,
            None => continue,
        };

        if first.eq_ignore_ascii_case("vertex") {
            let x_str = parts.next().ok_or_else(|| {
                Error::Stl(format!(
                    "Missing x coordinate in vertex line: '{}'",
                    trimmed
                ))
            })?;
            let y_str = parts.next().ok_or_else(|| {
                Error::Stl(format!(
                    "Missing y coordinate in vertex line: '{}'",
                    trimmed
                ))
            })?;
            let z_str = parts.next().ok_or_else(|| {
                Error::Stl(format!(
                    "Missing z coordinate in vertex line: '{}'",
                    trimmed
                ))
            })?;

            let x: f32 = x_str.parse().map_err(|_| {
                Error::Stl(format!(
                    "Invalid x coordinate in vertex line: '{}'",
                    trimmed
                ))
            })?;
            let y: f32 = y_str.parse().map_err(|_| {
                Error::Stl(format!(
                    "Invalid y coordinate in vertex line: '{}'",
                    trimmed
                ))
            })?;
            let z: f32 = z_str.parse().map_err(|_| {
                Error::Stl(format!(
                    "Invalid z coordinate in vertex line: '{}'",
                    trimmed
                ))
            })?;

            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                return Err(Error::Stl(format!(
                    "Non-finite vertex coordinates in vertex line: '{}'",
                    trimmed
                )));
            }

            let idx = mesh.add_vertex(x, y, z);
            current_triangle_verts.push(idx);
        } else if first.eq_ignore_ascii_case("endfacet") {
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
        buf.write_u32::<LittleEndian>(triangles.len() as u32)
            .unwrap();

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

    #[test]
    fn test_parallel_binary_stl_large_mesh_determinism() {
        // Generate 10,000 synthetic triangles spanning multiple 4096-facet chunks
        let num_triangles = 10_000;
        let mut triangles = Vec::with_capacity(num_triangles);
        for i in 0..num_triangles {
            let base = i as f32;
            let v1 = [base, 0.0, 0.0];
            let v2 = [base + 1.0, 0.0, 0.0];
            let v3 = [base, 1.0, 0.0];
            triangles.push((v1, v2, v3));
        }

        let data = create_synthetic_binary_stl(&triangles);
        let mesh = read_stl_from_bytes(&data).expect("Should parse multi-chunk binary STL");

        assert_eq!(mesh.triangle_count(), num_triangles);
        assert_eq!(mesh.vertex_count(), num_triangles * 3);

        // Verify deterministic index and coordinate ordering
        for i in 0..num_triangles {
            let t = mesh.triangles[i];
            let expected_base_v = (i * 3) as u32;
            assert_eq!(t.v1, expected_base_v);
            assert_eq!(t.v2, expected_base_v + 1);
            assert_eq!(t.v3, expected_base_v + 2);

            let base = i as f32;
            assert_eq!(mesh.vertices[t.v1 as usize], Vertex::new(base, 0.0, 0.0));
            assert_eq!(
                mesh.vertices[t.v2 as usize],
                Vertex::new(base + 1.0, 0.0, 0.0)
            );
            assert_eq!(mesh.vertices[t.v3 as usize], Vertex::new(base, 1.0, 0.0));
        }
    }

    #[test]
    fn test_ascii_stl_case_insensitivity_and_crlf() {
        let mixed_ascii = "SOLID Uppercase_Mesh\r\nFACET NORMAL 0.0 0.0 1.0\r\n  OUTER LOOP\r\n    VERTEX 1.0e-01 2.0E+01 3.5\r\n    Vertex 4.0 5.0 6.0\r\n    vertex 7.0 8.0 9.0\r\n  ENDLOOP\r\nENDFACET\r\nENDSOLID\r\n";
        let mesh = read_stl_from_bytes(mixed_ascii.as_bytes())
            .expect("Should parse uppercase ASCII STL with CRLF");
        assert_eq!(mesh.triangle_count(), 1);
        assert_eq!(mesh.vertex_count(), 3);
        assert_eq!(mesh.vertices[0], Vertex::new(0.1, 20.0, 3.5));
    }

    #[test]
    fn test_autodetect_binary_with_solid_header_and_trailing_padding() {
        let tri = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let mut bin_data = create_synthetic_binary_stl(&[tri]);
        // Overwrite header to start with "solid MyPartName"
        let solid_prefix = b"solid MyPartName from CAD";
        bin_data[..solid_prefix.len()].copy_from_slice(solid_prefix);
        // Append 16 bytes of trailing metadata/padding
        bin_data.extend_from_slice(&[0xaa; 16]);

        let mesh = read_stl_from_bytes(&bin_data)
            .expect("Should autodetect binary STL despite 'solid' header and padding");
        assert_eq!(mesh.triangle_count(), 1);
    }

    #[test]
    fn test_binary_stl_non_finite_coordinate_rejected() {
        let tri = ([f32::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let bin_data = create_synthetic_binary_stl(&[tri]);
        let res = read_stl_from_bytes(&bin_data);
        assert!(res.is_err());
        let err_msg = format!("{}", res.unwrap_err());
        assert!(err_msg.contains("non-finite"));
    }

    #[test]
    fn test_ascii_stl_non_finite_coordinate_rejected() {
        let nan_ascii = "solid test\nfacet normal 0 0 1\nouter loop\nvertex NaN 0.0 0.0\nvertex 1.0 0.0 0.0\nvertex 0.0 1.0 0.0\nendloop\nendfacet\nendsolid\n";
        let res = read_stl_from_bytes(nan_ascii.as_bytes());
        assert!(res.is_err());
        let err_msg = format!("{}", res.unwrap_err());
        assert!(err_msg.contains("Non-finite"));

        let inf_y = "solid test\nfacet normal 0 0 1\nouter loop\nvertex 0.0 inf 0.0\nvertex 1.0 0.0 0.0\nvertex 0.0 1.0 0.0\nendloop\nendfacet\nendsolid\n";
        assert!(read_stl_from_bytes(inf_y.as_bytes()).is_err());

        let neg_inf_z = "solid test\nfacet normal 0 0 1\nouter loop\nvertex 0.0 0.0 -inf\nvertex 1.0 0.0 0.0\nvertex 0.0 1.0 0.0\nendloop\nendfacet\nendsolid\n";
        assert!(read_stl_from_bytes(neg_inf_z.as_bytes()).is_err());
    }

    #[test]
    fn test_autodetect_binary_with_solid_header_control_chars_without_null() {
        // Construct binary STL starting with "solid " where no byte after offset 84 is 0x00,
        // trailing bytes exceed expected_len, and non-ASCII control characters are present.
        let mut data = Vec::new();
        let mut header = [b' '; 80];
        header[..5].copy_from_slice(b"solid");
        data.extend_from_slice(&header);
        data.extend_from_slice(&1u32.to_le_bytes());

        // Non-zero byte floats: 1.1f32, 2.3f32, 3.7f32
        let f_a = 1.1f32.to_le_bytes();
        let f_b = 2.3f32.to_le_bytes();
        let f_c = 3.7f32.to_le_bytes();
        assert!(!f_a.contains(&0) && !f_b.contains(&0) && !f_c.contains(&0));

        // Normal
        data.extend_from_slice(&f_a);
        data.extend_from_slice(&f_b);
        data.extend_from_slice(&f_c);
        // V1, V2, V3
        data.extend_from_slice(&f_a);
        data.extend_from_slice(&f_a);
        data.extend_from_slice(&f_a);
        data.extend_from_slice(&f_b);
        data.extend_from_slice(&f_a);
        data.extend_from_slice(&f_a);
        data.extend_from_slice(&f_a);
        data.extend_from_slice(&f_c);
        data.extend_from_slice(&f_a);
        // Attribute byte count with control byte 0x01 (no NUL bytes)
        data.extend_from_slice(&[0x01, 0x02]);
        // Extra trailing bytes without NUL so file_len != expected_len
        data.extend_from_slice(&[0x21; 16]);

        assert!(!data[84..].contains(&0u8));
        let mesh = read_stl_from_bytes(&data).expect("Should detect binary via control chars");
        assert_eq!(mesh.triangle_count(), 1);
    }

    #[test]
    fn test_ascii_stl_indented_solid_and_short_files() {
        let indented = "  \t solid indented\nendsolid indented\n";
        let mesh = read_stl_from_bytes(indented.as_bytes()).unwrap();
        assert_eq!(mesh.triangle_count(), 0);

        let empty_mesh = read_stl_from_bytes(b"").unwrap();
        assert_eq!(empty_mesh.triangle_count(), 0);
    }

    #[test]
    fn test_binary_stl_zero_triangles_and_header_errors() {
        let zero_bin = create_synthetic_binary_stl(&[]);
        let mesh = read_stl_from_bytes(&zero_bin).unwrap();
        assert_eq!(mesh.triangle_count(), 0);
        assert_eq!(mesh.vertex_count(), 0);

        // Truncated 40-byte header via read_binary_stl directly
        let mut short_hdr = Cursor::new(vec![0u8; 40]);
        assert!(read_binary_stl(&mut short_hdr).is_err());

        // 80-byte header missing 4-byte triangle count
        let mut missing_count = Cursor::new(vec![0u8; 80]);
        assert!(read_binary_stl(&mut missing_count).is_err());

        // Non-finite coordinates on Y and Z axes in binary STL
        let inf_y = create_synthetic_binary_stl(&[(
            [0.0, f32::INFINITY, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        )]);
        assert!(read_stl_from_bytes(&inf_y).is_err());
        let neg_inf_z = create_synthetic_binary_stl(&[(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, f32::NEG_INFINITY],
            [0.0, 1.0, 0.0],
        )]);
        assert!(read_stl_from_bytes(&neg_inf_z).is_err());
    }

    #[test]
    fn test_ascii_stl_malformed_lines_and_incomplete_facets() {
        let missing_x = "solid s\nvertex\nendsolid\n";
        assert!(read_stl_from_bytes(missing_x.as_bytes()).is_err());
        let missing_y = "solid s\nvertex 1.0\nendsolid\n";
        assert!(read_stl_from_bytes(missing_y.as_bytes()).is_err());
        let missing_z = "solid s\nvertex 1.0 2.0\nendsolid\n";
        assert!(read_stl_from_bytes(missing_z.as_bytes()).is_err());

        let bad_x = "solid s\nvertex abc 0 0\nendsolid\n";
        assert!(read_stl_from_bytes(bad_x.as_bytes()).is_err());
        let bad_y = "solid s\nvertex 0 def 0\nendsolid\n";
        assert!(read_stl_from_bytes(bad_y.as_bytes()).is_err());
        let bad_z = "solid s\nvertex 0 0 ghi\nendsolid\n";
        assert!(read_stl_from_bytes(bad_z.as_bytes()).is_err());

        // Incomplete facet (only 2 vertices before endfacet) is ignored without panic
        let incomplete_facet = "solid s\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nendloop\nendfacet\nendsolid\n";
        let mesh = read_stl_from_bytes(incomplete_facet.as_bytes()).unwrap();
        assert_eq!(mesh.triangle_count(), 0);
    }

    #[test]
    fn test_read_stl_from_file_nonexistent_errors() {
        let res = read_stl_from_file("/nonexistent/path/model.stl");
        assert!(res.is_err());
    }
}
