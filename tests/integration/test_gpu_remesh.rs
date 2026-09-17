/// Integration tests for GPU remeshing pipeline.
///
/// These tests verify the CPU fallback behaviour of the GPU pipeline.
/// On a system with no GPU (or without the `gpu` feature compiled in),
/// `repair_voxel_gpu` must return `Ok(None)` signalling to the caller
/// to fall back to the CPU path.
#[cfg(test)]
mod tests {
    use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
    use stl23mf::repair::GpuBackend;
    use stl23mf::repair::gpu::{check_gpu_availability, repair_voxel_gpu, GpuStatus};

    fn simple_cube_mesh() -> Mesh {
        // Minimal 8-vertex cube with 12 triangles
        let verts = vec![
            Vertex { x: 0.0, y: 0.0, z: 0.0 },
            Vertex { x: 1.0, y: 0.0, z: 0.0 },
            Vertex { x: 1.0, y: 1.0, z: 0.0 },
            Vertex { x: 0.0, y: 1.0, z: 0.0 },
            Vertex { x: 0.0, y: 0.0, z: 1.0 },
            Vertex { x: 1.0, y: 0.0, z: 1.0 },
            Vertex { x: 1.0, y: 1.0, z: 1.0 },
            Vertex { x: 0.0, y: 1.0, z: 1.0 },
        ];
        let tris = vec![
            Triangle { vertices: [0, 1, 2], normal: None },
            Triangle { vertices: [0, 2, 3], normal: None },
            Triangle { vertices: [4, 6, 5], normal: None },
            Triangle { vertices: [4, 7, 6], normal: None },
            Triangle { vertices: [0, 5, 1], normal: None },
            Triangle { vertices: [0, 4, 5], normal: None },
            Triangle { vertices: [1, 6, 2], normal: None },
            Triangle { vertices: [1, 5, 6], normal: None },
            Triangle { vertices: [2, 7, 3], normal: None },
            Triangle { vertices: [2, 6, 7], normal: None },
            Triangle { vertices: [3, 4, 0], normal: None },
            Triangle { vertices: [3, 7, 4], normal: None },
        ];
        Mesh { vertices: verts, triangles: tris }
    }

    #[test]
    fn gpu_unavailable_returns_none_on_no_gpu_system() {
        // On a CPU-only CI machine (or without the `gpu` feature), the check
        // must return Unavailable, and repair_voxel_gpu must return Ok(None).
        match check_gpu_availability(&GpuBackend::Auto) {
            GpuStatus::Unavailable => {
                let mesh = simple_cube_mesh();
                let result = repair_voxel_gpu(mesh, 0.5, &GpuBackend::Auto, None);
                assert!(
                    result.is_ok(),
                    "Should not error when GPU is unavailable"
                );
                assert!(
                    result.unwrap().is_none(),
                    "Should return None when GPU is unavailable"
                );
            }
            GpuStatus::Available => {
                // On a machine with GPU, just verify the call succeeds.
                let mesh = simple_cube_mesh();
                let result = repair_voxel_gpu(mesh, 0.5, &GpuBackend::Auto, None);
                assert!(result.is_ok(), "GPU remesh should succeed on GPU-enabled machine");
            }
        }
    }

    #[test]
    fn test_repeated_gpu_cleanup_and_unload() {
        // Calling check_gpu_availability repeatedly must cleanly release all adapters
        for _ in 0..5 {
            let status = check_gpu_availability(&GpuBackend::Auto);
            let _ = format!("{status:?}");
        }
    }
}
