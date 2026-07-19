use crate::error::{Result, Stl23mfError};
use crate::models::mesh::Mesh;
use lib3mf;
use std::path::Path;

pub fn read_threemf<P: AsRef<Path>>(path: P) -> Result<Mesh> {
    let _path = path.as_ref();
    Err(Stl23mfError::Threemf(
        "3MF reading not yet implemented".to_string(),
    ))
}

pub fn write_threemf<P: AsRef<Path>>(path: P, mesh: &Mesh) -> Result<()> {
    let mut model = lib3mf::Model::new();

    let mut lib3mf_mesh = lib3mf::Mesh::new();

    for v in &mesh.vertices {
        lib3mf_mesh
            .vertices
            .push(lib3mf::Vertex::new(v.x as f64, v.y as f64, v.z as f64));
    }

    for t in &mesh.triangles {
        lib3mf_mesh.triangles.push(lib3mf::Triangle::new(
            t.vertices[0],
            t.vertices[1],
            t.vertices[2],
        ));
    }

    let mut object = lib3mf::Object::new(1);
    object.mesh = Some(lib3mf_mesh);

    model.resources.objects.push(object);
    model.build.items.push(lib3mf::BuildItem::new(1));

    let path_ref = path.as_ref();
    // Ensure absolute path because lib3mf might have issues with relative paths in some environments
    let absolute_path = if path_ref.is_absolute() {
        path_ref.to_path_buf()
    } else {
        std::env::current_dir()?.join(path_ref)
    };

    model
        .write_to_file(
            absolute_path
                .to_str()
                .ok_or_else(|| Stl23mfError::Threemf("Invalid path".to_string()))?,
        )
        .map_err(|e| Stl23mfError::Threemf(e.to_string()))?;

    Ok(())
}
