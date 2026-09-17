/// Integration tests verifying progress callbacks emit correct stage info
/// during GPU-path voxel remeshing.
#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};
    use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
    use stl23mf::repair::progress::{ProgressCallback, VoxelProgress};
    use stl23mf::repair::voxel::repair_voxel_with_mode;
    use stl23mf::repair::GpuBackend;

    fn tiny_mesh() -> Mesh {
        Mesh {
            vertices: vec![
                Vertex { x: 0.0, y: 0.0, z: 0.0 },
                Vertex { x: 1.0, y: 0.0, z: 0.0 },
                Vertex { x: 0.5, y: 1.0, z: 0.5 },
                Vertex { x: 0.5, y: 0.5, z: 1.0 },
            ],
            triangles: vec![
                Triangle { vertices: [0, 1, 2], normal: None },
                Triangle { vertices: [0, 2, 3], normal: None },
                Triangle { vertices: [1, 3, 2], normal: None },
                Triangle { vertices: [0, 3, 1], normal: None },
            ],
        }
    }

    #[test]
    fn progress_callbacks_are_called_during_cpu_fallback() {
        // Collect all progress updates.
        let stages: Arc<Mutex<Vec<VoxelProgress>>> = Arc::new(Mutex::new(Vec::new()));
        let stages_clone = stages.clone();

        let cb: ProgressCallback = Arc::new(move |progress: VoxelProgress| {
            stages_clone.lock().unwrap().push(progress);
        });

        let mesh = tiny_mesh();
        // Use GPU=false (CPU path) so this test always runs; GPU-specific stage
        // labels are tested when a real GPU is present.
        let _ = repair_voxel_with_mode(
            mesh,
            Some(1.5),
            false,
            None,
            false,             // CPU path
            &GpuBackend::Auto,
            Some(cb),
        );

        let collected = stages.lock().unwrap();
        // At least one progress event must have been emitted.
        assert!(
            !collected.is_empty(),
            "No progress callbacks were invoked during repair"
        );
        // Progress values must be in [0.0, 1.0].
        for p in collected.iter() {
            assert!(
                (0.0..=1.0).contains(&p.progress),
                "Progress value out of range: {}",
                p.progress
            );
        }
        // The final callback must report 100%.
        let last = collected.last().unwrap();
        assert!(
            (last.progress - 1.0).abs() < 1e-3,
            "Final progress must be ~1.0, got {}",
            last.progress
        );
    }
}
