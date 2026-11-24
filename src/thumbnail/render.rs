use std::io::Cursor;

use crate::error::{Error, Result};
use crate::mesh::Mesh;
use crate::repair::{SimplifyOptions, SimplifyPreset, simplify_mesh};
use crate::thumbnail::camera::{BoundingBox, Camera};
use crate::thumbnail::grid::GridRenderer;
use crate::thumbnail::rasterizer::{FrameBuffer, Rasterizer};

#[derive(Debug, Clone)]
pub struct ThumbnailOptions {
    pub width: u32,
    pub height: u32,
    pub show_grid: bool,
}

impl Default for ThumbnailOptions {
    fn default() -> Self {
        Self {
            width: 512,
            height: 512,
            show_grid: true,
        }
    }
}

/// Generates an isometric PNG thumbnail of the mesh with slicer styling and optional print bed grid.
pub fn generate_thumbnail(mesh: &Mesh, options: &ThumbnailOptions) -> Result<Vec<u8>> {
    let bbox = match BoundingBox::from_mesh(mesh) {
        Some(b) => b,
        None => {
            // Return empty 1x1 transparent PNG if mesh has no vertices
            return encode_png(&[0, 0, 0, 0], 1, 1);
        }
    };

    // If mesh has huge number of triangles, simplify for fast thumbnail rendering
    let render_mesh = if mesh.triangles.len() > 300_000 {
        let mut simplified = mesh.clone();
        let _ = simplify_mesh(
            &mut simplified,
            &SimplifyOptions::with_preset(SimplifyPreset::High),
        );
        simplified
    } else {
        mesh.clone()
    };

    let camera = Camera::new_isometric(&bbox, options.width, options.height);
    let mut fb = FrameBuffer::new(options.width as usize, options.height as usize);

    // 1. Draw print bed grid on ground plane
    if options.show_grid {
        let grid = GridRenderer::new();
        grid.render_grid(&mut fb, &bbox, &camera);
    }

    // 2. Draw 3D mesh triangles
    let rasterizer = Rasterizer::new();
    rasterizer.rasterize_mesh(&mut fb, &render_mesh, &camera);

    // 3. Encode to PNG
    encode_png(&fb.color_buffer, options.width, options.height)
}

fn encode_png(rgba_data: &[u8], width: u32, height: u32) -> Result<Vec<u8>> {
    let mut buffer = Cursor::new(Vec::new());

    let mut encoder = png::Encoder::new(&mut buffer, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);

    let mut writer = encoder.write_header().map_err(|e| {
        Error::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        ))
    })?;

    writer.write_image_data(rgba_data).map_err(|e| {
        Error::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        ))
    })?;

    drop(writer);

    Ok(buffer.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{Triangle, Vertex};

    #[test]
    fn test_generate_thumbnail_valid_png() {
        let mut mesh = Mesh::new();
        // A simple pyramid
        mesh.vertices.push(Vertex::new(-10.0, -10.0, 0.0));
        mesh.vertices.push(Vertex::new(10.0, -10.0, 0.0));
        mesh.vertices.push(Vertex::new(10.0, 10.0, 0.0));
        mesh.vertices.push(Vertex::new(-10.0, 10.0, 0.0));
        mesh.vertices.push(Vertex::new(0.0, 0.0, 15.0));

        // Base
        mesh.triangles.push(Triangle::new(0, 2, 1));
        mesh.triangles.push(Triangle::new(0, 3, 2));
        // Sides
        mesh.triangles.push(Triangle::new(0, 1, 4));
        mesh.triangles.push(Triangle::new(1, 2, 4));
        mesh.triangles.push(Triangle::new(2, 3, 4));
        mesh.triangles.push(Triangle::new(3, 0, 4));

        let options = ThumbnailOptions {
            width: 128,
            height: 128,
            show_grid: true,
        };

        let png_bytes = generate_thumbnail(&mesh, &options).expect("PNG generation failed");

        // Verify PNG magic header
        assert!(png_bytes.len() > 8);
        assert_eq!(&png_bytes[0..8], b"\x89PNG\r\n\x1a\n");

        // Decode with png reader to verify integrity
        let cursor = Cursor::new(png_bytes);
        let decoder = png::Decoder::new(cursor);
        let mut reader = decoder.read_info().expect("Failed to read PNG info");
        let info = reader.info();
        assert_eq!(info.width, 128);
        assert_eq!(info.height, 128);
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);

        let mut buf = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut buf).expect("Failed to decode frame");
    }

    #[test]
    fn test_empty_mesh_thumbnail() {
        let empty = Mesh::new();
        let options = ThumbnailOptions::default();
        let png_bytes =
            generate_thumbnail(&empty, &options).expect("Empty mesh PNG generation failed");
        assert_eq!(&png_bytes[0..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn test_thumbnail_no_grid_transparent_background_and_rectangular_size() {
        use crate::test_helpers::make_cube;

        let cube = make_cube([0.0, 0.0, 0.0], 10.0);
        let decode = |bytes: &[u8]| -> (png::OutputInfo, Vec<u8>) {
            let decoder = png::Decoder::new(Cursor::new(bytes));
            let mut reader = decoder.read_info().unwrap();
            let mut buf = vec![0; reader.output_buffer_size()];
            let info = reader.next_frame(&mut buf).unwrap();
            (info, buf)
        };

        let with_grid = generate_thumbnail(
            &cube,
            &ThumbnailOptions {
                width: 160,
                height: 100,
                show_grid: true,
            },
        )
        .unwrap();
        let without_grid = generate_thumbnail(
            &cube,
            &ThumbnailOptions {
                width: 160,
                height: 100,
                show_grid: false,
            },
        )
        .unwrap();

        let (info_g, buf_g) = decode(&with_grid);
        let (info_ng, buf_ng) = decode(&without_grid);
        assert_eq!(info_ng.width, 160);
        assert_eq!(info_ng.height, 100);
        assert_eq!(info_g.width, 160);

        // Background corner pixel (0,0) must remain 100% transparent
        assert_eq!(buf_ng[3], 0);

        let non_empty_g = buf_g.as_chunks::<4>().0.iter().filter(|c| c[3] > 0).count();
        let non_empty_ng = buf_ng
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|c| c[3] > 0)
            .count();
        assert!(non_empty_ng > 0);
        assert!(non_empty_g > non_empty_ng);
    }
}
