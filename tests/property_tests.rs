mod common;

use proptest::prelude::*;
use stl23mf::io::{
    read_3mf_from_bytes_with_thumbnail, read_stl_from_bytes, write_3mf_to_bytes_with_thumbnail,
};
use stl23mf::repair::{compact_vertices, simplify_planar_mesh, weld_vertices};
use stl23mf::{Mesh, MeshHealth, RepairLevel, RepairPipeline};

fn arb_coord() -> impl Strategy<Value = f32> {
    (-1000.0f32..1000.0f32).prop_map(|v| if v == 0.0 { 0.0 } else { v })
}

fn arb_point() -> impl Strategy<Value = [f32; 3]> {
    [arb_coord(), arb_coord(), arb_coord()]
}

fn arb_triangle_pts() -> impl Strategy<Value = ([f32; 3], [f32; 3], [f32; 3])> {
    (arb_point(), arb_point(), arb_point())
}

fn arb_mesh() -> impl Strategy<Value = Mesh> {
    prop::collection::vec(arb_point(), 3..20).prop_flat_map(|pts| {
        let n = pts.len() as u32;
        prop::collection::vec((0..n, 0..n, 0..n), 1..25).prop_map(move |tris| {
            let mut m = Mesh::new();
            for p in &pts {
                m.add_vertex(p[0], p[1], p[2]);
            }
            for (a, b, c) in tris {
                m.add_triangle(a, b, c);
            }
            m
        })
    })
}

fn arb_health() -> impl Strategy<Value = MeshHealth> {
    (0usize..20, 0usize..20, 0usize..50).prop_map(|(open, nm, manifold)| {
        let total = open + nm + manifold;
        let is_watertight = total > 0 && open == 0 && nm == 0;
        MeshHealth {
            is_watertight,
            open_edges: open,
            non_manifold_edges: nm,
            manifold_edges: manifold,
            total_edges: total,
            component_count: usize::from(total > 0),
        }
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn prop_binary_stl_roundtrip(tris in prop::collection::vec(arb_triangle_pts(), 0..32)) {
        let mut bytes = Vec::with_capacity(84 + tris.len() * 50);
        bytes.extend_from_slice(&[b' '; 80]);
        bytes.extend_from_slice(&(tris.len() as u32).to_le_bytes());
        for &(v1, v2, v3) in &tris {
            bytes.extend_from_slice(&0.0f32.to_le_bytes());
            bytes.extend_from_slice(&0.0f32.to_le_bytes());
            bytes.extend_from_slice(&1.0f32.to_le_bytes());
            for v in [v1, v2, v3] {
                for c in v {
                    bytes.extend_from_slice(&c.to_le_bytes());
                }
            }
            bytes.extend_from_slice(&0u16.to_le_bytes());
        }

        let mesh = read_stl_from_bytes(&bytes).expect("valid binary STL must parse");
        prop_assert_eq!(mesh.triangle_count(), tris.len());
        prop_assert_eq!(mesh.vertex_count(), tris.len() * 3);
        for (i, &(v1, v2, v3)) in tris.iter().enumerate() {
            let t = mesh.triangles[i];
            let p1 = mesh.vertices[t.v1 as usize];
            let p2 = mesh.vertices[t.v2 as usize];
            let p3 = mesh.vertices[t.v3 as usize];
            prop_assert_eq!([p1.x, p1.y, p1.z], v1);
            prop_assert_eq!([p2.x, p2.y, p2.z], v2);
            prop_assert_eq!([p3.x, p3.y, p3.z], v3);
        }
    }

    #[test]
    fn prop_threemf_roundtrip_with_optional_thumbnail(
        mesh in arb_mesh(),
        thumb in prop::option::of(prop::collection::vec(any::<u8>(), 1..64)),
    ) {
        let bytes = write_3mf_to_bytes_with_thumbnail(&mesh, thumb.as_deref())
            .expect("3MF serialization must succeed");
        let (reloaded, reloaded_thumb) = read_3mf_from_bytes_with_thumbnail(&bytes)
            .expect("3MF deserialization must succeed");

        prop_assert_eq!(reloaded.vertex_count(), mesh.vertex_count());
        prop_assert_eq!(reloaded.triangle_count(), mesh.triangle_count());
        prop_assert_eq!(reloaded.triangles, mesh.triangles);
        for (a, b) in reloaded.vertices.iter().zip(mesh.vertices.iter()) {
            prop_assert!((a.x - b.x).abs() < 1e-4);
            prop_assert!((a.y - b.y).abs() < 1e-4);
            prop_assert!((a.z - b.z).abs() < 1e-4);
        }
        prop_assert_eq!(reloaded_thumb, thumb);
    }

    #[test]
    fn prop_stl_parser_never_panics_on_arbitrary_bytes(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        let _ = read_stl_from_bytes(&bytes);
    }

    #[test]
    fn prop_threemf_parser_never_panics_on_arbitrary_bytes(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        let _ = stl23mf::io::read_3mf_from_bytes(&bytes);
    }

    #[test]
    fn prop_mesh_health_strictly_better_invariants(
        a in arb_health(),
        b in arb_health(),
        ra in 0u8..=6u8,
        rb in 0u8..=6u8,
    ) {
        // Irreflexivity
        prop_assert!(!a.is_strictly_better(&a, ra, ra));
        // Asymmetry
        if a.is_strictly_better(&b, ra, rb) {
            prop_assert!(!b.is_strictly_better(&a, rb, ra));
        }

        // Empty mesh disqualification
        let empty = MeshHealth::analyze(&Mesh::new());
        prop_assert!(!empty.is_strictly_better(&a, 0, 6));
        if a.total_edges > 0 {
            prop_assert!(a.is_strictly_better(&empty, 6, 0));
        }
    }

    #[test]
    fn prop_weld_and_compact_idempotent(mut mesh in arb_mesh()) {
        // Inject a duplicated vertex on the first triangle to exercise welding
        if !mesh.vertices.is_empty() {
            let v0 = mesh.vertices[0];
            let dup = mesh.add_vertex(v0.x, v0.y, v0.z);
            mesh.add_triangle(dup, 0, 1.min(mesh.vertex_count() as u32 - 1));
        }
        let _ = weld_vertices(&mut mesh, 1e-4);
        let _ = compact_vertices(&mut mesh);

        prop_assert_eq!(weld_vertices(&mut mesh, 1e-4), 0);
        prop_assert_eq!(compact_vertices(&mut mesh), 0);
    }

    #[test]
    fn prop_watertight_box_preserved_across_repairs(
        dx in 1.0f32..100.0f32,
        dy in 1.0f32..100.0f32,
        dz in 1.0f32..100.0f32,
    ) {
        let mut box_mesh = Mesh::new();
        let v0 = box_mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = box_mesh.add_vertex(dx, 0.0, 0.0);
        let v2 = box_mesh.add_vertex(dx, dy, 0.0);
        let v3 = box_mesh.add_vertex(0.0, dy, 0.0);
        let v4 = box_mesh.add_vertex(0.0, 0.0, dz);
        let v5 = box_mesh.add_vertex(dx, 0.0, dz);
        let v6 = box_mesh.add_vertex(dx, dy, dz);
        let v7 = box_mesh.add_vertex(0.0, dy, dz);
        box_mesh.add_triangle(v0, v2, v1);
        box_mesh.add_triangle(v0, v3, v2);
        box_mesh.add_triangle(v4, v5, v6);
        box_mesh.add_triangle(v4, v6, v7);
        box_mesh.add_triangle(v0, v1, v5);
        box_mesh.add_triangle(v0, v5, v4);
        box_mesh.add_triangle(v3, v6, v2);
        box_mesh.add_triangle(v3, v7, v6);
        box_mesh.add_triangle(v0, v4, v7);
        box_mesh.add_triangle(v0, v7, v3);
        box_mesh.add_triangle(v1, v2, v6);
        box_mesh.add_triangle(v1, v6, v5);

        for level in [
            RepairLevel::Light,
            RepairLevel::Medium,
            RepairLevel::Max,
            RepairLevel::Extra,
        ] {
            let mut m = box_mesh.clone();
            let _ = RepairPipeline::new(level).apply(&mut m);
            let h = MeshHealth::analyze(&m);
            prop_assert!(h.is_watertight);
            prop_assert_eq!(h.open_edges, 0);
            prop_assert_eq!(h.non_manifold_edges, 0);
        }

        let mut planar_m = box_mesh;
        let _ = simplify_planar_mesh(&mut planar_m, 0.5);
        prop_assert!(MeshHealth::analyze(&planar_m).is_watertight);
    }
}
