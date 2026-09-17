/// Unit tests verifying empty mesh bypass in GPU remeshing.
#[cfg(test)]
mod tests {
    use stl23mf::models::mesh::Mesh;
    use stl23mf::repair::gpu::repair_voxel_gpu;
    use stl23mf::repair::voxel::repair_voxel_with_mode;
    use stl23mf::repair::GpuBackend;

    #[test]
    fn empty_mesh_bypasses_gpu_pipeline() {
        let empty_mesh = Mesh::new();
        // Even if GPU is requested, an empty mesh must bypass GPU initialization
        // and return Ok(Some(empty_mesh)) without errors.
        let result = repair_voxel_gpu(empty_mesh.clone(), 1.0, &GpuBackend::Auto, None);
        assert!(result.is_ok(), "Empty mesh must not fail GPU remesh");
        let opt = result.unwrap();
        assert!(opt.is_some(), "Empty mesh must return Some(mesh)");
        let mesh = opt.unwrap();
        assert!(mesh.vertices.is_empty());
        assert!(mesh.triangles.is_empty());
    }

    #[test]
    fn empty_mesh_bypasses_voxel_remeshing_with_gpu_flag() {
        let empty_mesh = Mesh::new();
        let result = repair_voxel_with_mode(
            empty_mesh,
            Some(1.0),
            false,
            None,
            true, // use_gpu = true
            &GpuBackend::Auto,
            None,
        );
        assert!(result.is_ok(), "Empty mesh must succeed in repair_voxel_with_mode");
        let mesh = result.unwrap();
        assert!(mesh.vertices.is_empty());
        assert!(mesh.triangles.is_empty());
    }
}
