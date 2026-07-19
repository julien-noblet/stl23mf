use baby_shark::geometry::primitives::triangle3::Triangle3;
#[allow(unused_imports)]
use baby_shark::geometry::traits::RealNumber;
use baby_shark::mesh::traits::Triangles;
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Triangle {
    pub vertices: [usize; 3],
    pub normal: Option<[f32; 3]>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<Triangle>,
}

impl Mesh {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            triangles: Vec::new(),
        }
    }
}

impl Triangles for Mesh {
    type Scalar = f32;

    fn triangles(&self) -> impl Iterator<Item = Triangle3<Self::Scalar>> {
        self.triangles.iter().map(|t| {
            let v1 = &self.vertices[t.vertices[0]];
            let v2 = &self.vertices[t.vertices[1]];
            let v3 = &self.vertices[t.vertices[2]];
            Triangle3::new(
                Vector3::new(v1.x, v1.y, v1.z),
                Vector3::new(v2.x, v2.y, v2.z),
                Vector3::new(v3.x, v3.y, v3.z),
            )
        })
    }
}
