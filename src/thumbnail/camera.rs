use crate::mesh::{Mesh, Vertex};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn from_vertex(v: &Vertex) -> Self {
        Self::new(v.x, v.y, v.z)
    }

    pub fn add(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    pub fn sub(&self, other: &Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    pub fn scale(&self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(&self, other: &Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(&self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalize(&self) -> Self {
        let len = self.length();
        if len > 1e-8 {
            self.scale(1.0 / len)
        } else {
            Self::new(0.0, 0.0, 1.0)
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BoundingBox {
    pub min: Vec3,
    pub max: Vec3,
}

impl BoundingBox {
    pub fn from_mesh(mesh: &Mesh) -> Option<Self> {
        if mesh.vertices.is_empty() {
            return None;
        }

        let mut min = Vec3::new(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = Vec3::new(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);

        for v in &mesh.vertices {
            min.x = min.x.min(v.x);
            min.y = min.y.min(v.y);
            min.z = min.z.min(v.z);
            max.x = max.x.max(v.x);
            max.y = max.y.max(v.y);
            max.z = max.z.max(v.z);
        }

        Some(Self { min, max })
    }

    pub fn center(&self) -> Vec3 {
        Vec3::new(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
            (self.min.z + self.max.z) * 0.5,
        )
    }

    pub fn size(&self) -> Vec3 {
        Vec3::new(
            self.max.x - self.min.x,
            self.max.y - self.min.y,
            self.max.z - self.min.z,
        )
    }

    pub fn max_extent(&self) -> f32 {
        let s = self.size();
        s.x.max(s.y).max(s.z)
    }
}

#[derive(Debug, Clone)]
pub struct Camera {
    pub center: Vec3,
    pub scale: f32,
    pub width: f32,
    pub height: f32,
    pub rot_matrix: [[f32; 3]; 3],
}

impl Camera {
    /// Creates an isometric camera fitted to the given bounding box and viewport.
    /// In 3D printing coordinates, Z is Up, X is Right, Y is Depth/Back.
    pub fn new_isometric(bbox: &BoundingBox, width: u32, height: u32) -> Self {
        let center = bbox.center();

        // Isometric angles:
        // Yaw (azimuth around Z axis): -45° to see front-right
        let yaw = -std::f32::consts::FRAC_PI_4;
        // Pitch (elevation): ~35.264° = atan(1 / sqrt(2))
        let pitch = (1.0f32 / 2.0f32.sqrt()).atan();

        let cos_y = yaw.cos();
        let sin_y = yaw.sin();
        let cos_p = pitch.cos();
        let sin_p = pitch.sin();

        // Rotation matrix taking world coordinates (relative to center) to camera space:
        // cam_x = cos_y * x - sin_y * y
        // cam_y = -sin_p * sin_y * x - sin_p * cos_y * y + cos_p * z
        // cam_z = cos_p * sin_y * x + cos_p * cos_y * y + sin_p * z
        let r00 = cos_y;
        let r01 = -sin_y;
        let r02 = 0.0;

        let r10 = -sin_p * sin_y;
        let r11 = -sin_p * cos_y;
        let r12 = cos_p;

        let r20 = cos_p * sin_y;
        let r21 = cos_p * cos_y;
        let r22 = sin_p;

        let rot_matrix = [[r00, r01, r02], [r10, r11, r12], [r20, r21, r22]];

        // Determine bounding box corners in camera space to fit scale
        let corners = [
            Vec3::new(bbox.min.x, bbox.min.y, bbox.min.z),
            Vec3::new(bbox.max.x, bbox.min.y, bbox.min.z),
            Vec3::new(bbox.min.x, bbox.max.y, bbox.min.z),
            Vec3::new(bbox.max.x, bbox.max.y, bbox.min.z),
            Vec3::new(bbox.min.x, bbox.min.y, bbox.max.z),
            Vec3::new(bbox.max.x, bbox.min.y, bbox.max.z),
            Vec3::new(bbox.min.x, bbox.max.y, bbox.max.z),
            Vec3::new(bbox.max.x, bbox.max.y, bbox.max.z),
        ];

        let mut min_cx = f32::INFINITY;
        let mut max_cx = f32::NEG_INFINITY;
        let mut min_cy = f32::INFINITY;
        let mut max_cy = f32::NEG_INFINITY;

        for corner in &corners {
            let rel = corner.sub(&center);
            let cx = r00 * rel.x + r01 * rel.y + r02 * rel.z;
            let cy = r10 * rel.x + r11 * rel.y + r12 * rel.z;

            min_cx = min_cx.min(cx);
            max_cx = max_cx.max(cx);
            min_cy = min_cy.min(cy);
            max_cy = max_cy.max(cy);
        }

        let extent_x = (max_cx - min_cx).max(1e-4);
        let extent_y = (max_cy - min_cy).max(1e-4);

        // Allow 15% margin on borders
        let w = width as f32;
        let h = height as f32;
        let usable_w = w * 0.75;
        let usable_h = h * 0.75;

        let scale_x = usable_w / extent_x;
        let scale_y = usable_h / extent_y;
        let raw_scale = scale_x.min(scale_y);
        let scale = if raw_scale.is_finite() && raw_scale > 1e-6 {
            raw_scale
        } else {
            1.0
        };

        Self {
            center,
            scale,
            width: w,
            height: h,
            rot_matrix,
        }
    }

    /// Projects a 3D point into screen coordinates (x, y, depth_z).
    /// Screen x: [0, width], screen y: [0, height] (y=0 at top), depth_z: positive depth.
    pub fn project(&self, point: &Vec3) -> (f32, f32, f32) {
        let rel = point.sub(&self.center);

        let cx = self.rot_matrix[0][0] * rel.x
            + self.rot_matrix[0][1] * rel.y
            + self.rot_matrix[0][2] * rel.z;
        let cy = self.rot_matrix[1][0] * rel.x
            + self.rot_matrix[1][1] * rel.y
            + self.rot_matrix[1][2] * rel.z;
        let cz = self.rot_matrix[2][0] * rel.x
            + self.rot_matrix[2][1] * rel.y
            + self.rot_matrix[2][2] * rel.z;

        let screen_x = self.width * 0.5 + cx * self.scale;
        // Invert Y so that positive camera Y goes upward on screen
        let screen_y = self.height * 0.5 - cy * self.scale;

        (screen_x, screen_y, cz)
    }

    /// Rotates a 3D normal vector into camera space for lighting calculations.
    pub fn rotate_normal(&self, normal: &Vec3) -> Vec3 {
        Vec3::new(
            self.rot_matrix[0][0] * normal.x
                + self.rot_matrix[0][1] * normal.y
                + self.rot_matrix[0][2] * normal.z,
            self.rot_matrix[1][0] * normal.x
                + self.rot_matrix[1][1] * normal.y
                + self.rot_matrix[1][2] * normal.z,
            self.rot_matrix[2][0] * normal.x
                + self.rot_matrix[2][1] * normal.y
                + self.rot_matrix[2][2] * normal.z,
        )
        .normalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounding_box_empty_and_cube() {
        let empty = Mesh::new();
        assert!(BoundingBox::from_mesh(&empty).is_none());

        let mut mesh = Mesh::new();
        mesh.vertices.push(Vertex::new(-10.0, -10.0, 0.0));
        mesh.vertices.push(Vertex::new(10.0, 10.0, 20.0));

        let bbox = BoundingBox::from_mesh(&mesh).unwrap();
        assert_eq!(bbox.center(), Vec3::new(0.0, 0.0, 10.0));
        assert_eq!(bbox.size(), Vec3::new(20.0, 20.0, 20.0));
        assert_eq!(bbox.max_extent(), 20.0);
    }

    #[test]
    fn test_camera_projection_centering() {
        let mut mesh = Mesh::new();
        mesh.vertices.push(Vertex::new(-10.0, -10.0, -10.0));
        mesh.vertices.push(Vertex::new(10.0, 10.0, 10.0));

        let bbox = BoundingBox::from_mesh(&mesh).unwrap();
        let camera = Camera::new_isometric(&bbox, 512, 512);

        let (cx, cy, _) = camera.project(&bbox.center());
        assert!((cx - 256.0).abs() < 1e-3);
        assert!((cy - 256.0).abs() < 1e-3);
    }

    #[test]
    fn test_camera_projection_flat_mesh() {
        let mut mesh = Mesh::new();
        // Flat 2D plane with Z = 0
        mesh.vertices.push(Vertex::new(0.0, 0.0, 0.0));
        mesh.vertices.push(Vertex::new(10.0, 10.0, 0.0));

        let bbox = BoundingBox::from_mesh(&mesh).unwrap();
        let camera = Camera::new_isometric(&bbox, 512, 512);

        assert!(
            camera.scale.is_finite(),
            "Scale must be finite for flat plane"
        );
        assert!(camera.scale > 0.0, "Scale must be positive for flat plane");

        let (cx, cy, cz) = camera.project(&bbox.center());
        assert!(cx.is_finite());
        assert!(cy.is_finite());
        assert!(cz.is_finite());
    }

    #[test]
    fn test_normal_rotation() {
        let bbox = BoundingBox {
            min: Vec3::new(-1.0, -1.0, -1.0),
            max: Vec3::new(1.0, 1.0, 1.0),
        };
        let camera = Camera::new_isometric(&bbox, 512, 512);
        let n = Vec3::new(0.0, 0.0, 1.0);
        let rotated = camera.rotate_normal(&n);
        assert!((rotated.length() - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_vec3_ops_and_degenerate_point_and_autofit() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, -1.0, 2.0);
        assert_eq!(a.add(&b), Vec3::new(5.0, 1.0, 5.0));
        assert_eq!(a.sub(&b), Vec3::new(-3.0, 3.0, 1.0));
        assert_eq!(a.scale(2.0), Vec3::new(2.0, 4.0, 6.0));
        assert!((a.dot(&b) - 8.0).abs() < 1e-6);
        assert_eq!(
            Vec3::new(1.0, 0.0, 0.0).cross(&Vec3::new(0.0, 1.0, 0.0)),
            Vec3::new(0.0, 0.0, 1.0)
        );
        assert_eq!(
            Vec3::new(0.0, 0.0, 0.0).normalize(),
            Vec3::new(0.0, 0.0, 1.0)
        );

        // Single-point degenerate bounding box (zero extent on all 3 axes)
        let pt_bbox = BoundingBox {
            min: Vec3::new(5.0, 5.0, 5.0),
            max: Vec3::new(5.0, 5.0, 5.0),
        };
        let pt_cam = Camera::new_isometric(&pt_bbox, 256, 256);
        assert!(pt_cam.scale.is_finite() && pt_cam.scale > 0.0);

        // Huge (1e5) and tiny (1e-2) cube auto-fit: all 8 corners fit inside viewport
        for extent in [1e5f32, 1e-2f32] {
            let bbox = BoundingBox {
                min: Vec3::new(0.0, 0.0, 0.0),
                max: Vec3::new(extent, extent, extent),
            };
            let cam = Camera::new_isometric(&bbox, 512, 512);
            assert!(cam.scale.is_finite() && cam.scale > 0.0);
            for x in [0.0, extent] {
                for y in [0.0, extent] {
                    for z in [0.0, extent] {
                        let (sx, sy, sz) = cam.project(&Vec3::new(x, y, z));
                        assert!((0.0..=512.0).contains(&sx) && (0.0..=512.0).contains(&sy));
                        assert!(sz.is_finite());
                    }
                }
            }
        }
    }
}
