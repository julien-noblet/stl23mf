pub mod stl;
pub mod threemf;

pub use stl::{read_ascii_stl, read_binary_stl, read_stl, read_stl_from_bytes, read_stl_from_file};
pub use threemf::{
    read_3mf, read_3mf_from_bytes, read_3mf_from_file, write_3mf, write_3mf_to_bytes,
    write_3mf_to_file,
};

/// Loads a mesh from a file path, automatically detecting STL or 3MF format by extension or magic bytes.
pub fn load_mesh<P: AsRef<std::path::Path>>(path: P) -> crate::Result<crate::Mesh> {
    use std::io::Read;

    let p = path.as_ref();
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    match ext.as_deref() {
        Some("3mf") => read_3mf_from_file(p),
        Some("stl") => read_stl_from_file(p),
        _ => {
            let mut file = std::fs::File::open(p)?;
            let mut magic = [0u8; 4];
            let bytes_read = file.read(&mut magic)?;
            if bytes_read >= 4 && &magic == b"PK\x03\x04" {
                read_3mf_from_file(p)
            } else {
                read_stl_from_file(p)
            }
        }
    }
}
