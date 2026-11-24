#![allow(dead_code)]

use std::io::{Cursor, Write};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::mesh::{Mesh, Vertex};

/// Builds a closed, outward-oriented watertight cube (`[ox, ox+s] x [oy, oy+s] x [oz, oz+s]`).
pub(crate) fn make_cube(origin: [f32; 3], size: f32) -> Mesh {
    let [ox, oy, oz] = origin;
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(ox, oy, oz);
    let v1 = mesh.add_vertex(ox + size, oy, oz);
    let v2 = mesh.add_vertex(ox + size, oy + size, oz);
    let v3 = mesh.add_vertex(ox, oy + size, oz);
    let v4 = mesh.add_vertex(ox, oy, oz + size);
    let v5 = mesh.add_vertex(ox + size, oy, oz + size);
    let v6 = mesh.add_vertex(ox + size, oy + size, oz + size);
    let v7 = mesh.add_vertex(ox, oy + size, oz + size);

    // Bottom (z = oz)
    mesh.add_triangle(v0, v2, v1);
    mesh.add_triangle(v0, v3, v2);
    // Top (z = oz + size)
    mesh.add_triangle(v4, v5, v6);
    mesh.add_triangle(v4, v6, v7);
    // Front (y = oy)
    mesh.add_triangle(v0, v1, v5);
    mesh.add_triangle(v0, v5, v4);
    // Back (y = oy + size)
    mesh.add_triangle(v3, v6, v2);
    mesh.add_triangle(v3, v7, v6);
    // Left (x = ox)
    mesh.add_triangle(v0, v4, v7);
    mesh.add_triangle(v0, v7, v3);
    // Right (x = ox + size)
    mesh.add_triangle(v1, v2, v6);
    mesh.add_triangle(v1, v6, v5);

    mesh
}

/// Builds a closed cube whose triangle windings all point inward (negative signed volume).
pub(crate) fn make_inverted_cube(origin: [f32; 3], size: f32) -> Mesh {
    let mut mesh = make_cube(origin, size);
    for tri in &mut mesh.triangles {
        std::mem::swap(&mut tri.v2, &mut tri.v3);
    }
    mesh
}

/// Builds a cube missing its top face (`10` triangles, `4` open boundary edges).
pub(crate) fn make_open_cube(origin: [f32; 3], size: f32) -> Mesh {
    let [ox, oy, oz] = origin;
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(ox, oy, oz);
    let v1 = mesh.add_vertex(ox + size, oy, oz);
    let v2 = mesh.add_vertex(ox + size, oy + size, oz);
    let v3 = mesh.add_vertex(ox, oy + size, oz);
    let v4 = mesh.add_vertex(ox, oy, oz + size);
    let v5 = mesh.add_vertex(ox + size, oy, oz + size);
    let v6 = mesh.add_vertex(ox + size, oy + size, oz + size);
    let v7 = mesh.add_vertex(ox, oy + size, oz + size);

    // Bottom
    mesh.add_triangle(v0, v2, v1);
    mesh.add_triangle(v0, v3, v2);
    // Front
    mesh.add_triangle(v0, v1, v5);
    mesh.add_triangle(v0, v5, v4);
    // Back
    mesh.add_triangle(v3, v6, v2);
    mesh.add_triangle(v3, v7, v6);
    // Left
    mesh.add_triangle(v0, v4, v7);
    mesh.add_triangle(v0, v7, v3);
    // Right
    mesh.add_triangle(v1, v2, v6);
    mesh.add_triangle(v1, v6, v5);

    mesh
}

/// Builds an `n x n` subdivided flat plane on `Z = 0` (`2 * n * n` triangles).
pub(crate) fn make_subdivided_plane(n: usize, scale: f32) -> Mesh {
    let mut mesh = Mesh::new();
    let mut grid = vec![vec![0u32; n + 1]; n + 1];
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            *cell = mesh.add_vertex(x as f32 * scale, y as f32 * scale, 0.0);
        }
    }
    for y in 0..n {
        for x in 0..n {
            let v00 = grid[y][x];
            let v10 = grid[y][x + 1];
            let v11 = grid[y + 1][x + 1];
            let v01 = grid[y + 1][x];
            mesh.add_triangle(v00, v10, v11);
            mesh.add_triangle(v00, v11, v01);
        }
    }
    mesh
}

/// Builds a closed watertight box `[0, size]^3` where every face is subdivided into `subdiv x subdiv` quads.
pub(crate) fn make_subdivided_box(subdiv: usize, size: f32) -> Mesh {
    let mut mesh = Mesh::new();
    let s = subdiv.max(1);
    let step = size / s as f32;

    let mut add_quad_grid = |pt_fn: &dyn Fn(usize, usize) -> [f32; 3]| {
        let mut grid = vec![vec![0u32; s + 1]; s + 1];
        for (j, row) in grid.iter_mut().enumerate() {
            for (i, cell) in row.iter_mut().enumerate() {
                let p = pt_fn(i, j);
                *cell = mesh.add_vertex(p[0], p[1], p[2]);
            }
        }
        for j in 0..s {
            for i in 0..s {
                let a = grid[j][i];
                let b = grid[j][i + 1];
                let c = grid[j + 1][i + 1];
                let d = grid[j + 1][i];
                mesh.add_triangle(a, b, c);
                mesh.add_triangle(a, c, d);
            }
        }
    };

    // Top (z = size): i -> +x, j -> +y => normal +z
    add_quad_grid(&|i, j| [i as f32 * step, j as f32 * step, size]);
    // Bottom (z = 0): i -> +y, j -> +x => normal -z
    add_quad_grid(&|i, j| [j as f32 * step, i as f32 * step, 0.0]);
    // Front (y = 0): i -> +x, j -> +z => normal -y
    add_quad_grid(&|i, j| [i as f32 * step, 0.0, j as f32 * step]);
    // Back (y = size): i -> +z, j -> +x => normal +y
    add_quad_grid(&|i, j| [j as f32 * step, size, i as f32 * step]);
    // Left (x = 0): i -> +z, j -> +y => normal -x
    add_quad_grid(&|i, j| [0.0, j as f32 * step, i as f32 * step]);
    // Right (x = size): i -> +y, j -> +z => normal +x
    add_quad_grid(&|i, j| [size, i as f32 * step, j as f32 * step]);

    crate::repair::welding::weld_vertices(&mut mesh, 1e-5);
    crate::repair::welding::compact_vertices(&mut mesh);
    mesh
}

/// Builds a closed watertight UV sphere centered at the origin with outward winding.
pub(crate) fn make_uv_sphere(lat: usize, lon: usize, radius: f32) -> Mesh {
    let lat = lat.max(3);
    let lon = lon.max(4);
    let mut mesh = Mesh::new();

    let north = mesh.add_vertex(0.0, 0.0, radius);
    let mut rings = Vec::with_capacity(lat - 1);
    for r in 1..lat {
        let phi = std::f32::consts::PI * (r as f32) / (lat as f32);
        let sin_p = phi.sin();
        let cos_p = phi.cos();
        let mut ring = Vec::with_capacity(lon);
        for c in 0..lon {
            let theta = 2.0 * std::f32::consts::PI * (c as f32) / (lon as f32);
            ring.push(mesh.add_vertex(
                radius * sin_p * theta.cos(),
                radius * sin_p * theta.sin(),
                radius * cos_p,
            ));
        }
        rings.push(ring);
    }
    let south = mesh.add_vertex(0.0, 0.0, -radius);

    // North cap
    for c in 0..lon {
        let c_next = (c + 1) % lon;
        mesh.add_triangle(north, rings[0][c], rings[0][c_next]);
    }
    // Middle quads
    for r in 0..rings.len() - 1 {
        for c in 0..lon {
            let c_next = (c + 1) % lon;
            let a = rings[r][c];
            let b = rings[r + 1][c];
            let d = rings[r][c_next];
            let e = rings[r + 1][c_next];
            mesh.add_triangle(a, b, e);
            mesh.add_triangle(a, e, d);
        }
    }
    // South cap
    let last = &rings[rings.len() - 1];
    for c in 0..lon {
        let c_next = (c + 1) % lon;
        mesh.add_triangle(last[c], south, last[c_next]);
    }

    mesh
}

/// Builds a unit cube with an interior diagonal sheet attached at non-manifold edges.
pub(crate) fn make_cube_with_internal_sheet() -> Mesh {
    let mut mesh = make_cube([0.0, 0.0, 0.0], 1.0);
    // Vertices 0, 2, 6, 4 form the diagonal plane across the unit cube
    mesh.add_triangle(0, 2, 6);
    mesh.add_triangle(0, 6, 4);
    mesh
}

/// Builds a 10x10x10 cube plus a disconnected 1-triangle orphan island.
pub(crate) fn make_cube_with_orphan_island() -> Mesh {
    let mut mesh = make_cube([0.0, 0.0, 0.0], 10.0);
    let s0 = mesh.add_vertex(50.0, 50.0, 50.0);
    let s1 = mesh.add_vertex(51.0, 50.0, 50.0);
    let s2 = mesh.add_vertex(50.0, 51.0, 50.0);
    mesh.add_triangle(s0, s1, s2);
    mesh
}

/// Builds a 10x10x10 cube with an attached open fin along edge `(v1, v2)`.
pub(crate) fn make_cube_with_attached_fin() -> Mesh {
    let mut mesh = make_cube([0.0, 0.0, 0.0], 10.0);
    let tip = mesh.add_vertex(20.0, 5.0, 0.0);
    mesh.add_triangle(1, tip, 2);
    mesh
}

/// Builds a 3D non-manifold solid whose defects cannot be closed by `RepairLevel::Max`,
/// forcing `RepairLevel::Ultra` to execute `voxel_remesh` and produce a watertight manifold.
///
/// Uses an elongated `100 x 6 x 6` bar + attached open fin so voxelization at resolution `256`
/// allocates only ~127k voxels (fast in debug and `cargo-llvm-cov` runs).
pub(crate) fn make_non_manifold_voxel_target() -> Mesh {
    let mut mesh = Mesh::new();
    let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
    let v1 = mesh.add_vertex(100.0, 0.0, 0.0);
    let v2 = mesh.add_vertex(100.0, 6.0, 0.0);
    let v3 = mesh.add_vertex(0.0, 6.0, 0.0);
    let v4 = mesh.add_vertex(0.0, 0.0, 6.0);
    let v5 = mesh.add_vertex(100.0, 0.0, 6.0);
    let v6 = mesh.add_vertex(100.0, 6.0, 6.0);
    let v7 = mesh.add_vertex(0.0, 6.0, 6.0);

    mesh.add_triangle(v0, v2, v1);
    mesh.add_triangle(v0, v3, v2);
    mesh.add_triangle(v4, v5, v6);
    mesh.add_triangle(v4, v6, v7);
    mesh.add_triangle(v0, v1, v5);
    mesh.add_triangle(v0, v5, v4);
    mesh.add_triangle(v3, v6, v2);
    mesh.add_triangle(v3, v7, v6);
    mesh.add_triangle(v0, v4, v7);
    mesh.add_triangle(v0, v7, v3);
    mesh.add_triangle(v1, v2, v6);
    mesh.add_triangle(v1, v6, v5);

    let tip = mesh.add_vertex(104.0, 3.0, 0.0);
    mesh.add_triangle(v1, tip, v2);
    mesh
}

/// Serializes raw triangles into a valid binary STL byte buffer.
pub(crate) fn make_binary_stl_bytes(triangles: &[([f32; 3], [f32; 3], [f32; 3])]) -> Vec<u8> {
    let mut data = Vec::with_capacity(84 + triangles.len() * 50);
    data.extend_from_slice(&[b' '; 80]);
    data.extend_from_slice(&(triangles.len() as u32).to_le_bytes());

    for &(v1, v2, v3) in triangles {
        // Normal (0, 0, 1)
        data.extend_from_slice(&0.0f32.to_le_bytes());
        data.extend_from_slice(&0.0f32.to_le_bytes());
        data.extend_from_slice(&1.0f32.to_le_bytes());
        for v in [v1, v2, v3] {
            for c in v {
                data.extend_from_slice(&c.to_le_bytes());
            }
        }
        data.extend_from_slice(&0u16.to_le_bytes());
    }

    data
}

/// Creates an in-memory ZIP archive with arbitrary entries for testing 3MF parsing.
pub(crate) fn make_3mf_zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for &(name, contents) in entries {
            zip.start_file(name, options).unwrap();
            zip.write_all(contents).unwrap();
        }
        zip.finish().unwrap();
    }
    buf.into_inner()
}

/// Helper converting an arbitrary `Vertex` list and triangle list into a `Mesh`.
pub(crate) fn mesh_from_raw(verts: Vec<[f32; 3]>, tris: Vec<[u32; 3]>) -> Mesh {
    let mut mesh = Mesh::new();
    for [x, y, z] in verts {
        mesh.vertices.push(Vertex::new(x, y, z));
    }
    for [a, b, c] in tris {
        mesh.add_triangle(a, b, c);
    }
    mesh
}
