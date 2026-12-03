//! Tiny dependency-free CPU raster backend for [`RenderFrame`].

use arc::graphics::Color;

use super::{RenderCommand, RenderFrame};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
    pub width: usize,
    pub height: usize,
    /// Row-major RGBA8 pixels, top-left origin.
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    pub fn new(width: usize, height: usize, color: Color) -> Self {
        let mut image = Self {
            width,
            height,
            pixels: vec![0; width.saturating_mul(height).saturating_mul(4)],
        };
        image.clear(color);
        image
    }

    pub fn clear(&mut self, color: Color) {
        let rgba = color_bytes(color);
        for pixel in self.pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&rgba);
        }
    }

    pub fn pixel(&self, x: usize, y: usize) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = (y * self.width + x) * 4;
        Some(self.pixels[index..index + 4].try_into().unwrap())
    }

    pub fn to_ppm(&self) -> Vec<u8> {
        let mut output = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        for pixel in self.pixels.chunks_exact(4) {
            output.extend_from_slice(&pixel[..3]);
        }
        output
    }
}

#[derive(Debug, Default)]
pub struct CpuRenderer;

impl CpuRenderer {
    pub fn render(frame: &RenderFrame, width: usize, height: usize) -> RgbaImage {
        let mut image = RgbaImage::new(width, height, Color::BLACK);
        for command in &frame.commands {
            match command {
                RenderCommand::Clear(color) => image.clear(*color),
                RenderCommand::Tile(quad) => {
                    let x0 = quad.x.floor() as isize;
                    let y0 = quad.y.floor() as isize;
                    let x1 = (quad.x + quad.size).ceil() as isize;
                    let y1 = (quad.y + quad.size).ceil() as isize;
                    let rgba = color_bytes(quad.color);
                    for y in y0.max(0)..y1.min(height as isize) {
                        for x in x0.max(0)..x1.min(width as isize) {
                            let index = (y as usize * width + x as usize) * 4;
                            image.pixels[index..index + 4].copy_from_slice(&rgba);
                        }
                    }
                }
            }
        }
        image
    }
}

fn color_bytes(color: Color) -> [u8; 4] {
    [
        to_byte(color.r),
        to_byte(color.g),
        to_byte(color.b),
        to_byte(color.a),
    ]
}

fn to_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::{RenderFrame, TileQuad};

    #[test]
    fn rasterizes_tiles_and_exports_rgb_ppm() {
        let mut frame = RenderFrame::new();
        frame.clear(Color::BLACK);
        frame.tile(TileQuad {
            x: 1.0,
            y: 1.0,
            size: 2.0,
            color: Color::RED,
        });
        let image = CpuRenderer::render(&frame, 4, 4);
        assert_eq!(image.pixel(0, 0), Some([0, 0, 0, 255]));
        assert_eq!(image.pixel(1, 1), Some([255, 0, 0, 255]));
        assert_eq!(image.pixel(2, 2), Some([255, 0, 0, 255]));
        assert_eq!(&image.to_ppm()[..11], b"P6\n4 4\n255\n");
    }
}
