//! Shapes and text drawn into a premultiplied picture.

use crate::geometry::{Rect, Size};
use crate::theme::Rgb;

/// A panel drawn: `width` x `height` pixels, rows top to bottom.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// Premultiplied display RGB and its matching eight-bit alpha plane.
    pub pixels: Vec<[u8; 3]>,
    pub alpha: Vec<u8>,
}

/// Draws in design units onto pixels `scale` times as fine. Edges are
/// smoothed by how much of a pixel they cover.
pub struct Canvas {
    scale: f32,
    width: u32,
    height: u32,
    pixels: Vec<[u8; 3]>,
    alpha: Vec<u8>,
    opacity: u8,
}

fn premultiply(colour: Rgb, alpha: u8) -> [u8; 3] {
    colour.0.map(|v| ((u16::from(v) * u16::from(alpha) + 127) / 255) as u8)
}

// Coverage interpolates between two premultiplied pixels. A surface
// replaces the background at the same opacity, so cards never stack up
// to an opaque fill. Ink and controls use a target alpha of 255.
fn paint(pixel: &mut [u8; 3], alpha: &mut u8, colour: Rgb, target: u8, cover: f32) {
    if cover >= 1.0 {
        *pixel = colour.0;
        *alpha = target;
    } else if cover > 0.0 {
        *pixel = Rgb(*pixel).mix(colour, cover).0;
        *alpha = (f32::from(*alpha) + (f32::from(target) - f32::from(*alpha)) * cover).round() as u8;
    }
}

impl Canvas {
    pub fn panel(size: Size, scale: f32, background: Rgb, percent: u32) -> Self {
        let opacity = ((percent.clamp(40, 100) * 255 + 50) / 100) as u8;
        let valid = scale.is_finite() && scale > 0.0 && size.width > 0.0 && size.height > 0.0;
        let width = (size.width * scale).round().max(1.0) as u32;
        let height = (size.height * scale).round().max(1.0) as u32;
        // Bound allocations even if a caller passes an invalid output size.
        let valid = valid && width <= 16384 && height <= 16384 && width * height <= 8192 * 4320;
        let (width, height) = if valid { (width, height) } else { (1, 1) };
        Self {
            scale: if valid { scale } else { 1.0 },
            width,
            height,
            pixels: vec![premultiply(background, opacity); width as usize * height as usize],
            alpha: vec![opacity; width as usize * height as usize],
            opacity,
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The nearest pixel boundary, in design units.
    pub fn snap(&self, v: f32) -> f32 {
        let snapped = (v * self.scale).round() / self.scale;
        if snapped.is_finite() { snapped } else { v }
    }

    /// Lays `colour` over a pixel by `cover` (0 to 1), inside the clip.
    pub(crate) fn blend(&mut self, x: i32, y: i32, colour: Rgb, cover: f32) {
        if (0..self.width as i32).contains(&x) && (0..self.height as i32).contains(&y) && cover.is_finite() {
            let i = y as usize * self.width as usize + x as usize;
            paint(&mut self.pixels[i], &mut self.alpha[i], colour, 255, cover);
        }
    }

    pub fn fill(&mut self, rect: Rect, colour: Rgb) {
        self.put(rect, colour.0, 255);
    }

    /// The title's row or the selected one, at the panel's opacity.
    pub fn surface(&mut self, rect: Rect, colour: Rgb) {
        self.put(rect, premultiply(colour, self.opacity), self.opacity);
    }

    /// Edges on whole pixels.
    fn put(&mut self, rect: Rect, pixel: [u8; 3], alpha: u8) {
        let edge = |v: f32, most: u32| ((v * self.scale).round().max(0.0) as u32).min(most) as usize;
        let (x0, x1) = (edge(rect.x, self.width), edge(rect.right(), self.width));
        for y in edge(rect.y, self.height)..edge(rect.bottom(), self.height) {
            if x0 < x1 {
                let row = y * self.width as usize;
                self.pixels[row + x0..row + x1].fill(pixel);
                self.alpha[row + x0..row + x1].fill(alpha);
            }
        }
    }

    pub fn finish(self) -> Picture {
        Picture { alpha: self.alpha, width: self.width, height: self.height, pixels: self.pixels }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangles_are_whole_pixels_inside_the_picture() {
        let white = Rgb::hex(0xffffff);
        let mut c = Canvas::panel(Size::new(10.0, 4.0), 1.5, Rgb::hex(0), 40);
        c.fill(Rect::new(1.0, 1.0, 2.0, 1.0), white);
        c.surface(Rect::new(-5.0, 3.0, 99.0, 99.0), white);
        c.blend(0, 0, white, 0.5);
        c.blend(-1, 99, white, 1.0);
        let p = c.finish();
        assert_eq!((p.width, p.height), (15, 6));
        let at = |x: usize, y: usize| (p.pixels[y * 15 + x][0], p.alpha[y * 15 + x]);
        // 1.5 to 4.5 and 1.5 to 3: each edge at its nearest pixel.
        assert_eq!([at(1, 2), at(2, 2), at(4, 2), at(5, 2), at(2, 1), at(2, 3)], [(0, 102), (255, 255), (255, 255), (0, 102), (0, 102), (0, 102)]);
        assert_eq!((at(0, 5), at(14, 5)), ((102, 102), (102, 102)));
        assert_eq!(at(0, 0), (128, 179));
        for scale in [0.0, f32::NAN, f32::INFINITY, 1e9] {
            let mut c = Canvas::panel(Size::new(10.0, 4.0), scale, white, 100);
            c.fill(Rect::new(0.0, 0.0, 10.0, 4.0), white);
            assert_eq!(c.finish().width, 1);
        }
    }
}
