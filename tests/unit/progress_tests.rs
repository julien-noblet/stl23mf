use std::sync::{Arc, Mutex};
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use stl23mf::repair::voxel::{repair_voxel_with_mode, repair_voxel_chunked, MemoryProfile};
use stl23mf::repair::progress::VoxelProgress;

fn create_simple_test_mesh() -> Mesh {
    let mut mesh = Mesh::new();
    mesh.vertices.push(Vertex { x: 0.0, y: 0.0, z: 0.0 });
    mesh.vertices.push(Vertex { x: 1.0, y: 0.0, z: 0.0 });
    mesh.vertices.push(Vertex { x: 0.0, y: 1.0, z: 0.0 });
    mesh.triangles.push(Triangle {
        vertices: [0, 1, 2],
        normal: None,
    });
    mesh
}

#[test]
fn test_global_progress_reporting() {
    let mesh = create_simple_test_mesh();
    let events = Arc::new(Mutex::new(Vec::<VoxelProgress>::new()));
    let events_clone = events.clone();
    let callback = Arc::new(move |progress: VoxelProgress| {
        events_clone.lock().unwrap().push(progress);
    });

    let _repaired = repair_voxel_with_mode(
        mesh,
        Some(1.0),
        false,
        None,
        false,
        &stl23mf::repair::GpuBackend::Auto,
        Some(callback),
    ).unwrap();

    let guard = events.lock().unwrap();
    assert!(!guard.is_empty(), "Callback should be called");
    assert!(guard.iter().any(|e| e.stage.contains("remesh") || e.stage.contains("Remeshing")), "Should report remeshing");
    assert!(guard.iter().any(|e| e.progress == 1.0), "Should reach 100% progress");
}

#[test]
fn test_chunked_progress_reporting() {
    let mesh = create_simple_test_mesh();
    let events = Arc::new(Mutex::new(Vec::<VoxelProgress>::new()));
    let events_clone = events.clone();
    let callback = Arc::new(move |progress: VoxelProgress| {
        events_clone.lock().unwrap().push(progress);
    });

    let profile = MemoryProfile {
        budget_bytes: 512 * 1024 * 1024,
        chunk_triangle_target: 1,
        target_cells_per_axis: 256.0,
        work_file_path: std::env::temp_dir().join("stl23mf-test.work"),
    };

    let _repaired = repair_voxel_chunked(mesh, Some(1.0), &profile, Some(callback)).unwrap();

    let guard = events.lock().unwrap();
    assert!(!guard.is_empty(), "Callback should be called in chunked mode");
    assert!(guard.iter().any(|e| e.current_chunk.is_some()), "Should report chunk index");
    assert!(guard.iter().any(|e| e.progress >= 0.0 && e.progress <= 1.0), "Should report progress fractions");
}
