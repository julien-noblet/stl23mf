// voxelize.wgsl – GPU compute shader for triangle-to-voxel occupancy marking.
//
// Each invocation handles one triangle and marks every voxel cell that the
// triangle's AABB overlaps as occupied (value = 1).  A more precise test
// (actual triangle/voxel intersection) can replace the AABB test in a
// future optimisation pass without changing any surrounding Rust code.

struct Params {
    nx: u32,
    ny: u32,
    nz: u32,
    num_triangles: u32,
    origin_x: f32,
    origin_y: f32,
    origin_z: f32,
    voxel_size: f32,
}

@group(0) @binding(0) var<storage, read>       vertices : array<f32>;
@group(0) @binding(1) var<storage, read>       indices  : array<u32>;
@group(0) @binding(2) var<storage, read_write> grid     : array<atomic<u32>>;
@group(0) @binding(3) var<uniform>             params   : Params;

fn cell_index(x: u32, y: u32, z: u32) -> u32 {
    return x * params.ny * params.nz + y * params.nz + z;
}

@compute @workgroup_size(64)
fn voxelize_main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let tri = gid.x;
    if tri >= params.num_triangles {
        return;
    }

    // Fetch vertex positions (each vertex is 3 floats in the flat array)
    let i0 = indices[tri * 3u + 0u] * 3u;
    let i1 = indices[tri * 3u + 1u] * 3u;
    let i2 = indices[tri * 3u + 2u] * 3u;

    let v0 = vec3<f32>(vertices[i0], vertices[i0 + 1u], vertices[i0 + 2u]);
    let v1 = vec3<f32>(vertices[i1], vertices[i1 + 1u], vertices[i1 + 2u]);
    let v2 = vec3<f32>(vertices[i2], vertices[i2 + 1u], vertices[i2 + 2u]);

    // Compute AABB of the triangle in voxel-space
    let origin = vec3<f32>(params.origin_x, params.origin_y, params.origin_z);
    let vs = params.voxel_size;

    let mn = (min(v0, min(v1, v2)) - origin) / vs;
    let mx = (max(v0, max(v1, v2)) - origin) / vs;

    let x0 = u32(max(0.0, floor(mn.x)));
    let y0 = u32(max(0.0, floor(mn.y)));
    let z0 = u32(max(0.0, floor(mn.z)));
    let x1 = min(params.nx - 1u, u32(ceil(mx.x)));
    let y1 = min(params.ny - 1u, u32(ceil(mx.y)));
    let z1 = min(params.nz - 1u, u32(ceil(mx.z)));

    // Mark every cell in the AABB as occupied
    for (var x = x0; x <= x1; x++) {
        for (var y = y0; y <= y1; y++) {
            for (var z = z0; z <= z1; z++) {
                atomicStore(&grid[cell_index(x, y, z)], 1u);
            }
        }
    }
}
