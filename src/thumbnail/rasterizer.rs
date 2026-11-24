use crate::mesh::Mesh;
use crate::thumbnail::camera::{Camera, Vec3};

#[derive(Debug, Clone)]
pub struct FrameBuffer {
    pub width: usize,
    pub height: usize,
    pub color_buffer: Vec<u8>,
    pub depth_buffer: Vec<f32>,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        Self {
            width,
            height,
            color_buffer: vec![0u8; size * 4],
            depth_buffer: vec![f32::NEG_INFINITY; size],
        }
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, z: f32, color: [u8; 4]) {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            if z >= self.depth_buffer[idx] {
                self.depth_buffer[idx] = z;
                let c_idx = idx * 4;
                self.color_buffer[c_idx] = color[0];
                self.color_buffer[c_idx + 1] = color[1];
                self.color_buffer[c_idx + 2] = color[2];
                self.color_buffer[c_idx + 3] = color[3];
            }
        }
    }

    pub fn blend_pixel(&mut self, x: usize, y: usize, z: f32, color: [u8; 4]) {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            if z >= self.depth_buffer[idx] {
                let c_idx = idx * 4;
                let src_a = color[3] as f32 / 255.0;
                let dst_a = self.color_buffer[c_idx + 3] as f32 / 255.0;

                let out_a = src_a + dst_a * (1.0 - src_a);
                if out_a > 1e-4 {
                    let out_r = (color[0] as f32 * src_a
                        + self.color_buffer[c_idx] as f32 * dst_a * (1.0 - src_a))
                        / out_a;
                    let out_g = (color[1] as f32 * src_a
                        + self.color_buffer[c_idx + 1] as f32 * dst_a * (1.0 - src_a))
                        / out_a;
                    let out_b = (color[2] as f32 * src_a
                        + self.color_buffer[c_idx + 2] as f32 * dst_a * (1.0 - src_a))
                        / out_a;

                    self.color_buffer[c_idx] = out_r.clamp(0.0, 255.0) as u8;
                    self.color_buffer[c_idx + 1] = out_g.clamp(0.0, 255.0) as u8;
                    self.color_buffer[c_idx + 2] = out_b.clamp(0.0, 255.0) as u8;
                    self.color_buffer[c_idx + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

pub struct Rasterizer {
    key_light: Vec3,
    fill_light: Vec3,
}

impl Default for Rasterizer {
    fn default() -> Self {
        Self {
            // Key light from top-left-front in camera space
            key_light: Vec3::new(-0.5, 0.6, 0.6).normalize(),
            // Fill light from bottom-right-front in camera space
            fill_light: Vec3::new(0.6, -0.2, 0.4).normalize(),
        }
    }
}

impl Rasterizer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Rasterizes an in-memory mesh into the framebuffer.
    pub fn rasterize_mesh(&self, fb: &mut FrameBuffer, mesh: &Mesh, camera: &Camera) {
        if mesh.vertices.is_empty() || mesh.triangles.is_empty() {
            return;
        }

        // Project all vertices once into screen coordinates
        let projected: Vec<(f32, f32, f32)> = mesh
            .vertices
            .iter()
            .map(|v| camera.project(&Vec3::from_vertex(v)))
            .collect();

        for tri in &mesh.triangles {
            let i0 = tri.v1 as usize;
            let i1 = tri.v2 as usize;
            let i2 = tri.v3 as usize;

            if i0 >= projected.len() || i1 >= projected.len() || i2 >= projected.len() {
                continue;
            }

            let p0 = projected[i0];
            let p1 = projected[i1];
            let p2 = projected[i2];

            // 2D signed area (cross product in screen space) for back-face culling
            let signed_area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p1.1 - p0.1) * (p2.0 - p0.0);
            if signed_area <= 0.0 {
                // Back-face culled
                continue;
            }

            // Normal in camera space
            let v0 = Vec3::from_vertex(&mesh.vertices[i0]);
            let v1 = Vec3::from_vertex(&mesh.vertices[i1]);
            let v2 = Vec3::from_vertex(&mesh.vertices[i2]);
            let world_normal = v1.sub(&v0).cross(&v2.sub(&v0)).normalize();
            let cam_normal = camera.rotate_normal(&world_normal);

            // Calculate lighting and slicer blue/orange palette
            let color = self.shade_triangle(&cam_normal);

            self.rasterize_triangle(fb, p0, p1, p2, color);
        }
    }

    fn shade_triangle(&self, cam_normal: &Vec3) -> [u8; 4] {
        let key_dot = cam_normal.dot(&self.key_light).max(0.0);
        let fill_dot = cam_normal.dot(&self.fill_light).max(0.0);

        let intensity = 0.20 + 0.60 * key_dot + 0.25 * fill_dot;

        // Slicer aesthetic:
        // Dominant electric blue: RGB(25, 118, 210)
        // Upward / highlight warm orange: RGB(255, 112, 67)
        // Blend between blue and orange based on upward angle (cam_normal.y)
        let orange_factor = (cam_normal.y * 0.7 + key_dot * 0.3).clamp(0.0, 1.0);

        let blue_r = 25.0f32;
        let blue_g = 118.0f32;
        let blue_b = 210.0f32;

        let orange_r = 255.0f32;
        let orange_g = 112.0f32;
        let orange_b = 67.0f32;

        let base_r = blue_r * (1.0 - orange_factor) + orange_r * orange_factor;
        let base_g = blue_g * (1.0 - orange_factor) + orange_g * orange_factor;
        let base_b = blue_b * (1.0 - orange_factor) + orange_b * orange_factor;

        let final_r = (base_r * intensity).clamp(0.0, 255.0) as u8;
        let final_g = (base_g * intensity).clamp(0.0, 255.0) as u8;
        let final_b = (base_b * intensity).clamp(0.0, 255.0) as u8;

        [final_r, final_g, final_b, 255]
    }

    fn rasterize_triangle(
        &self,
        fb: &mut FrameBuffer,
        p0: (f32, f32, f32),
        p1: (f32, f32, f32),
        p2: (f32, f32, f32),
        color: [u8; 4],
    ) {
        let min_x = (p0.0.min(p1.0).min(p2.0).floor() as isize).max(0) as usize;
        let max_x = (p0.0.max(p1.0).max(p2.0).ceil() as isize).min(fb.width as isize - 1) as usize;
        let min_y = (p0.1.min(p1.1).min(p2.1).floor() as isize).max(0) as usize;
        let max_y = (p0.1.max(p1.1).max(p2.1).ceil() as isize).min(fb.height as isize - 1) as usize;

        if min_x > max_x || min_y > max_y {
            return;
        }

        let denom = (p1.1 - p2.1) * (p0.0 - p2.0) + (p2.0 - p1.0) * (p0.1 - p2.1);
        if denom.abs() < 1e-8 {
            return;
        }
        let inv_denom = 1.0 / denom;

        for y in min_y..=max_y {
            let py = y as f32 + 0.5;
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;

                let w0 = ((p1.1 - p2.1) * (px - p2.0) + (p2.0 - p1.0) * (py - p2.1)) * inv_denom;
                let w1 = ((p2.1 - p0.1) * (px - p2.0) + (p0.0 - p2.0) * (py - p2.1)) * inv_denom;
                let w2 = 1.0 - w0 - w1;

                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let z = w0 * p0.2 + w1 * p1.2 + w2 * p2.2;
                    fb.set_pixel(x, y, z, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Triangle, Vertex};
    use crate::thumbnail::camera::BoundingBox;

    #[test]
    fn test_framebuffer_depth_and_color() {
        let mut fb = FrameBuffer::new(10, 10);
        assert_eq!(fb.color_buffer[3], 0); // transparent background

        // Set pixel at depth 1.0
        fb.set_pixel(5, 5, 1.0, [100, 150, 200, 255]);
        let idx = (5 * 10 + 5) * 4;
        assert_eq!(&fb.color_buffer[idx..idx + 4], &[100, 150, 200, 255]);

        // Lower depth (behind) should not overwrite
        fb.set_pixel(5, 5, 0.5, [255, 0, 0, 255]);
        assert_eq!(&fb.color_buffer[idx..idx + 4], &[100, 150, 200, 255]);

        // Higher depth (in front) should overwrite
        fb.set_pixel(5, 5, 2.0, [50, 50, 50, 255]);
        assert_eq!(&fb.color_buffer[idx..idx + 4], &[50, 50, 50, 255]);
    }

    #[test]
    fn test_rasterize_single_triangle() {
        let mut mesh = Mesh::new();
        // Triangle centered around origin
        mesh.vertices.push(Vertex::new(-10.0, -10.0, 0.0));
        mesh.vertices.push(Vertex::new(10.0, -10.0, 0.0));
        mesh.vertices.push(Vertex::new(0.0, 10.0, 0.0));
        mesh.triangles.push(Triangle::new(0, 1, 2));

        let bbox = BoundingBox::from_mesh(&mesh).unwrap();
        let camera = Camera::new_isometric(&bbox, 64, 64);

        let mut fb = FrameBuffer::new(64, 64);
        let rasterizer = Rasterizer::new();
        rasterizer.rasterize_mesh(&mut fb, &mesh, &camera);

        // Verify that some pixels are colored (alpha == 255)
        let colored_count = fb
            .color_buffer
            .chunks_exact(4)
            .filter(|chunk| chunk[3] == 255)
            .count();

        assert!(
            colored_count > 0,
            "Rasterizer should draw pixels for the triangle"
        );
    }

    #[test]
    fn test_blend_pixel_culling_clipping_and_oob_indices() {
        // 1. FrameBuffer::blend_pixel alpha blending and depth test
        let mut fb = FrameBuffer::new(4, 4);
        fb.set_pixel(1, 1, 1.0, [0, 0, 200, 255]);
        // Behind depth -> ignored
        fb.blend_pixel(1, 1, 0.5, [255, 0, 0, 128]);
        let idx = (4 + 1) * 4;
        assert_eq!(&fb.color_buffer[idx..idx + 4], &[0, 0, 200, 255]);
        // In front with semi-transparent color -> blended
        fb.blend_pixel(1, 1, 2.0, [200, 0, 0, 128]);
        assert!(fb.color_buffer[idx] > 80 && fb.color_buffer[idx + 2] > 50);
        // Zero alpha on empty pixel -> stays transparent
        fb.blend_pixel(2, 2, 1.0, [100, 100, 100, 0]);
        assert_eq!(fb.color_buffer[(2 * 4 + 2) * 4 + 3], 0);

        // 2. Empty mesh and out-of-bounds triangle indices -> no panic, 0 pixels
        let rasterizer = Rasterizer::new();
        let empty = Mesh::new();
        let bbox = BoundingBox {
            min: Vec3::new(-10.0, -10.0, -10.0),
            max: Vec3::new(10.0, 10.0, 10.0),
        };
        let cam = Camera::new_isometric(&bbox, 32, 32);
        let mut fb_empty = FrameBuffer::new(32, 32);
        rasterizer.rasterize_mesh(&mut fb_empty, &empty, &cam);
        assert!(fb_empty.color_buffer.iter().all(|&b| b == 0));

        // 3. Back-face culling: reversed winding triangle draws 0 pixels
        let mut back = Mesh::new();
        back.vertices.push(Vertex::new(-10.0, -10.0, 0.0));
        back.vertices.push(Vertex::new(0.0, 10.0, 0.0));
        back.vertices.push(Vertex::new(10.0, -10.0, 0.0));
        back.triangles.push(Triangle::new(0, 1, 2)); // CW in screen space
        back.triangles.push(Triangle::new(0, 1, 99)); // out-of-bounds index ignored
        rasterizer.rasterize_mesh(&mut fb_empty, &back, &cam);
        assert!(fb_empty.color_buffer.iter().all(|&b| b == 0));

        // 4. Triangle completely outside viewport bounds -> clipped cleanly without panic
        rasterizer.rasterize_triangle(
            &mut fb,
            (100.0, 100.0, 1.0),
            (110.0, 100.0, 1.0),
            (100.0, 110.0, 1.0),
            [255, 255, 255, 255],
        );

        // 5. Shading upward vs downward normal (orange vs blue emphasis)
        let up_color = rasterizer.shade_triangle(&Vec3::new(0.0, 1.0, 0.3).normalize());
        let side_color = rasterizer.shade_triangle(&Vec3::new(-0.8, -0.5, 0.2).normalize());
        assert!(up_color[0] > side_color[0]);
        assert!(side_color[2] > side_color[0]);
    }
}
