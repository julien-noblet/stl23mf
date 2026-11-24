use crate::thumbnail::camera::{BoundingBox, Camera, Vec3};
use crate::thumbnail::rasterizer::FrameBuffer;

pub struct GridRenderer {
    grid_divisions: usize,
}

impl Default for GridRenderer {
    fn default() -> Self {
        Self { grid_divisions: 10 }
    }
}

impl GridRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Renders a print bed grid on the horizontal plane at z = min_z.
    pub fn render_grid(&self, fb: &mut FrameBuffer, bbox: &BoundingBox, camera: &Camera) {
        let center = bbox.center();
        let size = bbox.size();
        let ground_z = bbox.min.z;

        // Bed extent slightly larger than object's XY footprint
        let extent = (size.x.max(size.y) * 0.75).max(10.0);
        let min_x = center.x - extent;
        let max_x = center.x + extent;
        let min_y = center.y - extent;
        let max_y = center.y + extent;

        let step_x = (max_x - min_x) / self.grid_divisions as f32;
        let step_y = (max_y - min_y) / self.grid_divisions as f32;

        let normal_line_color = [160, 185, 210, 80]; // subtle semi-transparent light blue-grey
        let accent_line_color = [100, 140, 190, 140]; // darker border / axis

        // Draw lines parallel to Y (varying X)
        for i in 0..=self.grid_divisions {
            let x = min_x + i as f32 * step_x;
            let color = if i == 0 || i == self.grid_divisions || i == self.grid_divisions / 2 {
                accent_line_color
            } else {
                normal_line_color
            };

            let p0 = Vec3::new(x, min_y, ground_z);
            let p1 = Vec3::new(x, max_y, ground_z);
            self.draw_line(fb, camera, &p0, &p1, color);
        }

        // Draw lines parallel to X (varying Y)
        for j in 0..=self.grid_divisions {
            let y = min_y + j as f32 * step_y;
            let color = if j == 0 || j == self.grid_divisions || j == self.grid_divisions / 2 {
                accent_line_color
            } else {
                normal_line_color
            };

            let p0 = Vec3::new(min_x, y, ground_z);
            let p1 = Vec3::new(max_x, y, ground_z);
            self.draw_line(fb, camera, &p0, &p1, color);
        }
    }

    fn draw_line(
        &self,
        fb: &mut FrameBuffer,
        camera: &Camera,
        start: &Vec3,
        end: &Vec3,
        color: [u8; 4],
    ) {
        let (x0, y0, z0) = camera.project(start);
        let (x1, y1, z1) = camera.project(end);

        let dx = x1 - x0;
        let dy = y1 - y0;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist < 1.0 {
            let px = x0.round() as isize;
            let py = y0.round() as isize;
            if px >= 0 && px < fb.width as isize && py >= 0 && py < fb.height as isize {
                fb.blend_pixel(px as usize, py as usize, z0, color);
            }
            return;
        }

        let steps = (dist.ceil() as usize).max(1);
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let px = (x0 + dx * t).round() as isize;
            let py = (y0 + dy * t).round() as isize;
            let z = z0 + (z1 - z0) * t;

            if px >= 0 && px < fb.width as isize && py >= 0 && py < fb.height as isize {
                fb.blend_pixel(px as usize, py as usize, z, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_rendering_draws_lines() {
        let bbox = BoundingBox {
            min: Vec3::new(-10.0, -10.0, 0.0),
            max: Vec3::new(10.0, 10.0, 20.0),
        };
        let camera = Camera::new_isometric(&bbox, 64, 64);
        let mut fb = FrameBuffer::new(64, 64);

        let grid = GridRenderer::new();
        grid.render_grid(&mut fb, &bbox, &camera);

        // Verify that some pixels were blended
        let blended_count = fb
            .color_buffer
            .chunks_exact(4)
            .filter(|chunk| chunk[3] > 0)
            .count();

        assert!(
            blended_count > 0,
            "Grid lines should be drawn into the framebuffer"
        );
    }

    #[test]
    fn test_grid_draw_short_line_and_tiny_bbox() {
        let bbox = BoundingBox {
            min: Vec3::new(0.0, 0.0, 0.0),
            max: Vec3::new(0.01, 0.01, 0.01),
        };
        let camera = Camera::new_isometric(&bbox, 32, 32);
        let mut fb = FrameBuffer::new(32, 32);
        let grid = GridRenderer::new();

        // Direct short line (< 1 pixel)
        let p0 = Vec3::new(0.0, 0.0, 0.0);
        let p1 = Vec3::new(0.0001, 0.0001, 0.0);
        grid.draw_line(&mut fb, &camera, &p0, &p1, [200, 200, 200, 200]);

        // Also render full grid on tiny bbox
        grid.render_grid(&mut fb, &bbox, &camera);
        assert!(fb.color_buffer.as_chunks::<4>().0.iter().any(|c| c[3] > 0));
    }
}
