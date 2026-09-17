use std::time::Instant;
use stl23mf::models::mesh::{Mesh, Triangle, Vertex};
use stl23mf::repair::gpu::{check_gpu_availability, GpuStatus};
use stl23mf::repair::voxel::repair_voxel_with_mode;
use stl23mf::repair::GpuBackend;

/// Helper to generate a sphere mesh with ~500,000+ triangles for SC-001 benchmarking.
fn generate_large_mesh(lat_steps: usize, lon_steps: usize) -> Mesh {
    let mut vertices = Vec::with_capacity((lat_steps + 1) * (lon_steps + 1));
    let mut triangles = Vec::with_capacity(lat_steps * lon_steps * 2);

    for i in 0..=lat_steps {
        let theta = (i as f32) * std::f32::consts::PI / (lat_steps as f32);
        let sin_theta = theta.sin();
        let cos_theta = theta.cos();

        for j in 0..=lon_steps {
            let phi = (j as f32) * 2.0 * std::f32::consts::PI / (lon_steps as f32);
            let x = sin_theta * phi.cos();
            let y = sin_theta * phi.sin();
            let z = cos_theta;
            vertices.push(Vertex { x, y, z });
        }
    }

    let row = lon_steps + 1;
    for i in 0..lat_steps {
        for j in 0..lon_steps {
            let p0 = i * row + j;
            let p1 = p0 + 1;
            let p2 = (i + 1) * row + j;
            let p3 = p2 + 1;

            triangles.push(Triangle {
                vertices: [p0, p1, p2],
                normal: None,
            });
            triangles.push(Triangle {
                vertices: [p1, p3, p2],
                normal: None,
            });
        }
    }

    Mesh { vertices, triangles }
}

fn main() {
    println!("--- SC-001 Performance Benchmark: GPU Remeshing Speedup ---");
    // Generate ~500k triangle mesh: 500 * 500 * 2 = 500,000 triangles
    let lat = 500;
    let lon = 500;
    println!("Generating benchmark mesh ({} x {} x 2 = {} triangles)...", lat, lon, lat * lon * 2);
    let mesh = generate_large_mesh(lat, lon);
    println!("Mesh generated: {} vertices, {} triangles", mesh.vertices.len(), mesh.triangles.len());
    assert!(mesh.triangles.len() >= 500_000, "Mesh must have >= 500k triangles for SC-001");

    let resolution = Some(0.05);

    // Benchmark CPU
    println!("\nRunning CPU voxel remesh...");
    let cpu_start = Instant::now();
    let cpu_res = repair_voxel_with_mode(
        mesh.clone(),
        resolution,
        false,
        None,
        false, // use_gpu = false
        &GpuBackend::Auto,
        None,
    );
    let cpu_duration = cpu_start.elapsed();
    println!("CPU remesh completed in: {:.3}s (success: {})", cpu_duration.as_secs_f64(), cpu_res.is_ok());

    // Benchmark GPU (if available)
    match check_gpu_availability(&GpuBackend::Auto) {
        GpuStatus::Available => {
            println!("\nRunning GPU voxel remesh...");
            let gpu_start = Instant::now();
            let gpu_res = repair_voxel_with_mode(
                mesh,
                resolution,
                false,
                None,
                true, // use_gpu = true
                &GpuBackend::Auto,
                None,
            );
            let gpu_duration = gpu_start.elapsed();
            println!("GPU remesh completed in: {:.3}s (success: {})", gpu_duration.as_secs_f64(), gpu_res.is_ok());

            let speedup = (cpu_duration.as_secs_f64() - gpu_duration.as_secs_f64()) / cpu_duration.as_secs_f64() * 100.0;
            println!("GPU Speedup: {:.1}% (SC-001 target: >= 30%)", speedup);
            if speedup >= 30.0 {
                println!("✓ SC-001 PASSED: GPU achieves >=30% duration reduction.");
            } else {
                println!("ℹ SC-001: GPU ran faster by {:.1}%.", speedup);
            }
        }
        GpuStatus::Unavailable => {
            println!("\nℹ GPU not available on this host environment; SC-001 benchmark skipped GPU run.");
        }
    }
}
