use crate::error::Result;
use crate::models::mesh::{Mesh, Triangle, Vertex};
use memmap2::MmapOptions;
use std::fs::File;
use std::io::Cursor;
use std::path::Path;

pub fn read_stl<P: AsRef<Path>>(path: P) -> Result<Mesh> {
    let file = File::open(path.as_ref())?;

    // Attempt mmap for large files or as default
    let mmap = unsafe { MmapOptions::new().map(&file)? };
    let mut reader = Cursor::new(&mmap);

    let indexed_mesh = stl_io::read_stl(&mut reader)
        .map_err(|e| crate::error::Stl23mfError::StlParse(e.to_string()))?;

    let mut mesh = Mesh::new();
    mesh.vertices = indexed_mesh
        .vertices
        .iter()
        .map(|v| Vertex {
            x: v[0],
            y: v[1],
            z: v[2],
        })
        .collect();

    mesh.triangles = indexed_mesh
        .faces
        .iter()
        .map(|f| Triangle {
            vertices: [f.vertices[0], f.vertices[1], f.vertices[2]],
            normal: Some([f.normal[0], f.normal[1], f.normal[2]]),
        })
        .collect();

    Ok(mesh)
}

pub fn write_stl<P: AsRef<Path>>(path: P, mesh: &Mesh) -> Result<()> {
    let mut file = File::create(path)?;

    let stl_triangles: Vec<stl_io::Triangle> = mesh
        .triangles
        .iter()
        .map(|t| {
            let v1 = &mesh.vertices[t.vertices[0]];
            let v2 = &mesh.vertices[t.vertices[1]];
            let v3 = &mesh.vertices[t.vertices[2]];

            stl_io::Triangle {
                normal: stl_io::Vector(t.normal.unwrap_or([0.0, 0.0, 0.0])),
                vertices: [
                    stl_io::Vector([v1.x, v1.y, v1.z]),
                    stl_io::Vector([v2.x, v2.y, v2.z]),
                    stl_io::Vector([v3.x, v3.y, v3.z]),
                ],
            }
        })
        .collect();

    stl_io::write_stl(&mut file, stl_triangles.iter())?;
    Ok(())
}
