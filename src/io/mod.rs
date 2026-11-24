pub mod stl;
pub mod threemf;

pub use stl::{read_ascii_stl, read_binary_stl, read_stl, read_stl_from_bytes, read_stl_from_file};
pub use threemf::{
    read_3mf, read_3mf_from_bytes, read_3mf_from_bytes_with_thumbnail, read_3mf_from_file,
    read_3mf_from_file_with_thumbnail, read_3mf_with_thumbnail, write_3mf, write_3mf_to_bytes,
    write_3mf_to_bytes_with_thumbnail, write_3mf_to_file, write_3mf_to_file_with_thumbnail,
    write_3mf_with_thumbnail,
};

/// Loads a mesh and any optional embedded thumbnail from a file path.
pub fn load_mesh_with_thumbnail<P: AsRef<std::path::Path>>(
    path: P,
) -> crate::Result<(crate::Mesh, Option<Vec<u8>>)> {
    use std::io::Read;

    let p = path.as_ref();
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    match ext.as_deref() {
        Some("3mf") => read_3mf_from_file_with_thumbnail(p),
        Some("stl") => {
            let mesh = read_stl_from_file(p)?;
            Ok((mesh, None))
        }
        _ => {
            let mut file = std::fs::File::open(p)?;
            let mut magic = [0u8; 4];
            let bytes_read = file.read(&mut magic)?;
            if bytes_read >= 4 && &magic == b"PK\x03\x04" {
                read_3mf_from_file_with_thumbnail(p)
            } else {
                let mesh = read_stl_from_file(p)?;
                Ok((mesh, None))
            }
        }
    }
}

/// Loads a mesh from a file path, automatically detecting STL or 3MF format by extension or magic bytes.
pub fn load_mesh<P: AsRef<std::path::Path>>(path: P) -> crate::Result<crate::Mesh> {
    let (mesh, _) = load_mesh_with_thumbnail(path)?;
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{make_binary_stl_bytes, make_cube};
    use tempfile::tempdir;

    #[test]
    fn test_load_mesh_by_extension_case_insensitive() {
        let dir = tempdir().unwrap();
        let cube = make_cube([0.0, 0.0, 0.0], 5.0);

        let stl_path = dir.path().join("PART.STL");
        let stl_bytes =
            make_binary_stl_bytes(&[([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])]);
        std::fs::write(&stl_path, stl_bytes).unwrap();
        let (m_stl, thumb_stl) = load_mesh_with_thumbnail(&stl_path).unwrap();
        assert_eq!(m_stl.triangle_count(), 1);
        assert!(thumb_stl.is_none());

        let mf_path = dir.path().join("PART.3MF");
        let thumb_payload = b"PNG_DATA";
        write_3mf_to_file_with_thumbnail(&mf_path, &cube, Some(thumb_payload)).unwrap();
        let (m_3mf, thumb_3mf) = load_mesh_with_thumbnail(&mf_path).unwrap();
        assert_eq!(m_3mf.triangle_count(), 12);
        assert_eq!(thumb_3mf.as_deref(), Some(thumb_payload.as_slice()));

        let plain = load_mesh(&mf_path).unwrap();
        assert_eq!(plain.triangle_count(), 12);
    }

    #[test]
    fn test_load_mesh_fallback_by_magic_bytes() {
        let dir = tempdir().unwrap();
        let cube = make_cube([0.0, 0.0, 0.0], 2.0);
        let mf_bytes = write_3mf_to_bytes_with_thumbnail(&cube, Some(b"THUMB")).unwrap();

        // Extensionless file containing 3MF (ZIP magic bytes PK\x03\x04)
        let no_ext_3mf = dir.path().join("model_blob");
        std::fs::write(&no_ext_3mf, &mf_bytes).unwrap();
        let (m1, t1) = load_mesh_with_thumbnail(&no_ext_3mf).unwrap();
        assert_eq!(m1.triangle_count(), 12);
        assert_eq!(t1.as_deref(), Some(b"THUMB".as_slice()));

        // Unknown extension (.dat) containing 3MF
        let dat_3mf = dir.path().join("model.dat");
        std::fs::write(&dat_3mf, &mf_bytes).unwrap();
        let (m2, _) = load_mesh_with_thumbnail(&dat_3mf).unwrap();
        assert_eq!(m2.triangle_count(), 12);

        // Extensionless and .dat files containing STL
        let ascii_stl = b"solid tri\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid tri\n";
        let no_ext_stl = dir.path().join("stl_blob");
        std::fs::write(&no_ext_stl, ascii_stl).unwrap();
        let (m3, t3) = load_mesh_with_thumbnail(&no_ext_stl).unwrap();
        assert_eq!(m3.triangle_count(), 1);
        assert!(t3.is_none());

        let dat_stl = dir.path().join("stl.dat");
        std::fs::write(&dat_stl, ascii_stl).unwrap();
        let m4 = load_mesh(&dat_stl).unwrap();
        assert_eq!(m4.triangle_count(), 1);
    }

    #[test]
    fn test_load_mesh_missing_file_returns_io_error() {
        let dir = tempdir().unwrap();
        let missing = dir.path().join("does_not_exist.dat");
        let err = load_mesh_with_thumbnail(&missing).unwrap_err();
        assert!(matches!(err, crate::Error::Io(_)));
    }
}
