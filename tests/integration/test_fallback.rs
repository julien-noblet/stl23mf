/// Integration tests verifying CPU fallback when GPU initialization fails.
///
/// These tests simulate the scenario where `--gpu` is passed but the driver
/// or hardware is missing: the repair must complete using the CPU path.
#[cfg(test)]
mod tests {
    use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
    use stl23mf::repair::voxel::repair_voxel_with_mode;
    use stl23mf::repair::GpuBackend;

    fn tiny_mesh() -> Mesh {
        Mesh {
            vertices: vec![
                Vertex { x: 0.0, y: 0.0, z: 0.0 },
                Vertex { x: 1.0, y: 0.0, z: 0.0 },
                Vertex { x: 0.5, y: 1.0, z: 0.0 },
            ],
            triangles: vec![Triangle { vertices: [0, 1, 2], normal: None }],
        }
    }

    #[test]
    fn cpu_fallback_completes_when_gpu_unavailable() {
        // Request GPU but expect graceful fallback to CPU when GPU is absent.
        // The repair_voxel_with_mode function handles this internally:
        // if GPU returns None it proceeds with CPU.
        let mesh = tiny_mesh();
        let result = repair_voxel_with_mode(
            mesh,
            Some(1.0), // coarse resolution for speed
            false,
            None,
            true,              // use_gpu = true
            &GpuBackend::Auto, // Auto → probe → Unavailable → CPU
            None,
        );
        // Must not panic or return an error due to GPU absence.
        assert!(
            result.is_ok(),
            "CPU fallback must succeed when GPU is unavailable: {:?}",
            result.err()
        );
    }
}
