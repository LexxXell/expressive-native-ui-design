//! Visual primitives made of light: soft discs, luminous lines and glowing text.
//!
//! Everything is an ordinary textured triangle with an *additive* color (premultiplied, alpha zero),
//! so overlapping glows brighten each other and no custom shader is needed. One radial texture is
//! shared by all discs and lines; each piece of glowing text gets one blurred copy, made once.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::epaint::Vertex;
use eframe::egui::{
    Color32, ColorImage, Context, FontFamily, FontId, Galley, Mesh, Painter, Pos2, Rect, Shape, TextFormat,
    TextureHandle, TextureOptions, Vec2, pos2, text::LayoutJob, vec2,
};

const FALLOFF_SIZE: usize = 128;
/// Softness (points) and gain of the two layers of a text halo: the rim and the wide bloom. Thin
/// letters lose most of their coverage in the wide blur, hence the larger gain.
const HALO: [(f32, f32); 2] = [(2.2, 0.95), (11.0, 2.1)];
const HALO_MARGIN: f32 = 30.0;
/// Resizing can ask for many text sizes; the cache is emptied instead of growing without a limit.
const HALO_LIMIT: usize = 64;

/// The additive color that adds `strength` of `color` to whatever is below.
pub fn glow(color: Color32, strength: f32) -> Color32 {
    let channel = |value: u8| (f32::from(value) * strength.max(0.0)).round().min(255.0) as u8;
    Color32::from_rgba_premultiplied(channel(color.r()), channel(color.g()), channel(color.b()), 0)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// Compresses any sum of linear light into a color of at most `strength`, so that overlapping lights
/// become brighter without clipping to flat white.
pub fn expose(light: [f32; 3], strength: f32) -> Color32 {
    let [red, green, blue] =
        light.map(|value| ((1.0 - (-value.max(0.0)).exp()).powf(0.62) * strength.clamp(0.0, 1.0) * 255.0) as u8);
    Color32::from_rgba_premultiplied(red, green, blue, 0)
}

/// One line of spaced letters. The color is chosen when it is painted.
pub fn letters(painter: &Painter, text: &str, size: f32, spacing: f32) -> Arc<Galley> {
    let format = TextFormat {
        font_id: FontId::new(size, FontFamily::Proportional),
        extra_letter_spacing: spacing,
        color: Color32::PLACEHOLDER,
        ..TextFormat::default()
    };
    painter.layout_job(LayoutJob::single_section(text.to_owned(), format))
}

/// The text, and its width and the pixels per point in hundredths.
type HaloKey = (String, [u32; 2]);
/// The blurred letters, and the size to paint them in.
type Halo = (TextureHandle, Vec2);

pub struct Light {
    falloff: TextureHandle,
    halos: RefCell<HashMap<HaloKey, Halo>>,
}

/// Brightness at `distance` from the center (0) to the edge (1). It reaches zero: a glow that ends
/// above zero shows its square.
fn falloff(distance: f32) -> f32 {
    const STEEPNESS: f32 = 4.2;
    let edge = (-STEEPNESS).exp();
    (((-STEEPNESS * distance * distance).exp() - edge) / (1.0 - edge)).max(0.0)
}

fn white(coverage: f32) -> Color32 {
    Color32::from_white_alpha((coverage.clamp(0.0, 1.0) * 255.0).round() as u8)
}

impl Light {
    pub fn new(context: &Context) -> Self {
        let center = (FALLOFF_SIZE - 1) as f32 / 2.0;
        let pixels = (0..FALLOFF_SIZE * FALLOFF_SIZE)
            .map(|index| {
                let (x, y) = ((index % FALLOFF_SIZE) as f32, (index / FALLOFF_SIZE) as f32);
                white(falloff(vec2(x - center, y - center).length() / center))
            })
            .collect();
        let image = ColorImage::new([FALLOFF_SIZE, FALLOFF_SIZE], pixels);
        Self { falloff: context.load_texture("falloff", image, TextureOptions::LINEAR), halos: RefCell::default() }
    }

    pub fn disc(&self, painter: &Painter, center: Pos2, radius: f32, color: Color32) {
        self.ellipse(painter, center, Vec2::splat(radius), color);
    }

    pub fn ellipse(&self, painter: &Painter, center: Pos2, radii: Vec2, color: Color32) {
        if color != Color32::TRANSPARENT {
            let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
            painter.image(self.falloff.id(), Rect::from_center_size(center, radii * 2.0), whole, color);
        }
    }

    /// The glow of a line, `radius` to both sides, with its own color at each point.
    ///
    /// It is one strip with shared corners. Separate segments would overlap in every bend, and with
    /// additive colors each overlap is a bright knot.
    pub fn line(
        &self,
        painter: &Painter,
        points: &[Pos2],
        closed: bool,
        radius: f32,
        color: impl Fn(usize) -> Color32,
    ) {
        let count = points.len();
        if count < 2 {
            return;
        }
        let mut mesh = Mesh::with_texture(self.falloff.id());
        let direction = |from: usize, to: usize| (points[to] - points[from]).normalized();
        for (index, point) in points.iter().enumerate() {
            let (before, after) = if closed {
                ((index + count - 1) % count, (index + 1) % count)
            } else {
                (index.saturating_sub(1), (index + 1).min(count - 1))
            };
            let tangent = direction(before, after);
            // Keeps the width in bends, up to a limit for very sharp ones.
            let miter = match before == index || after == index {
                true => 1.0,
                false => 1.0 / direction(before, index).dot(tangent).max(0.5),
            };
            let side = tangent.rot90() * radius * miter;
            for (offset, v) in [(-side, 0.0), (side, 1.0)] {
                mesh.vertices.push(Vertex { pos: *point + offset, uv: pos2(0.5, v), color: color(index) });
            }
        }
        for segment in 0..if closed { count } else { count - 1 } {
            let (a, b) = (2 * segment as u32, 2 * ((segment + 1) % count) as u32);
            mesh.add_triangle(a, a + 1, b);
            mesh.add_triangle(a + 1, b + 1, b);
        }
        if !closed {
            // Round ends: the outer half of the radial texture.
            for (end, inner) in [(0, 1), (count - 1, count - 2)] {
                let outward = direction(inner, end) * radius;
                let side = outward.rot90();
                let first = mesh.vertices.len() as u32;
                for (offset, uv) in [
                    (side, pos2(0.5, 0.0)),
                    (side + outward, pos2(1.0, 0.0)),
                    (outward - side, pos2(1.0, 1.0)),
                    (-side, pos2(0.5, 1.0)),
                ] {
                    mesh.vertices.push(Vertex { pos: points[end] + offset, uv, color: color(end) });
                }
                mesh.add_triangle(first, first + 1, first + 2);
                mesh.add_triangle(first, first + 2, first + 3);
            }
        }
        painter.add(Shape::mesh(mesh));
    }

    /// Paints text with the bloom around it.
    pub fn text(&self, painter: &Painter, position: Pos2, galley: &Arc<Galley>, color: Color32, bloom: Color32) {
        if bloom != Color32::TRANSPARENT {
            let pixels_per_point = painter.ctx().pixels_per_point();
            let hundredths = |value: f32| (value * 100.0).round() as u32;
            let key = (galley.text().to_owned(), [hundredths(galley.size().x), hundredths(pixels_per_point)]);
            let mut halos = self.halos.borrow_mut();
            if halos.len() >= HALO_LIMIT && !halos.contains_key(&key) {
                halos.clear();
            }
            let (texture, size) = halos.entry(key).or_insert_with(|| halo(painter.ctx(), galley, pixels_per_point));
            let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
            let area = Rect::from_min_size(position - Vec2::splat(HALO_MARGIN), *size);
            painter.image(texture.id(), area, whole, bloom);
        }
        painter.galley(position, Arc::clone(galley), color);
    }

    #[cfg(test)]
    pub fn halo_count(&self) -> usize {
        self.halos.borrow().len()
    }
}

/// Copies the letters out of the font atlas and blurs them at the resolution of the screen.
fn halo(context: &Context, galley: &Galley, pixels_per_point: f32) -> Halo {
    let size = galley.size() + Vec2::splat(2.0 * HALO_MARGIN);
    let width = ((size.x * pixels_per_point).ceil() as usize).max(1);
    let height = ((size.y * pixels_per_point).ceil() as usize).max(1);
    #[allow(clippy::redundant_closure_for_method_calls)] // The method is not general enough here.
    let atlas = context.fonts(|fonts| fonts.image());
    let mut coverage = vec![0.0_f32; width * height];
    for row in &galley.rows {
        for glyph in &row.glyphs {
            let uv = glyph.uv_rect;
            let corner =
                (row.pos + glyph.pos.to_vec2() + uv.offset + Vec2::splat(HALO_MARGIN)).to_vec2() * pixels_per_point;
            let (left, top) = (corner.x.round().max(0.0) as usize, corner.y.round().max(0.0) as usize);
            for (y, source_y) in (uv.min[1]..uv.max[1]).enumerate() {
                for (x, source_x) in (uv.min[0]..uv.max[0]).enumerate() {
                    if left + x < width && top + y < height {
                        let alpha = atlas[(usize::from(source_x), usize::from(source_y))].a();
                        let target = &mut coverage[(top + y) * width + left + x];
                        *target = target.max(f32::from(alpha) / 255.0);
                    }
                }
            }
        }
    }
    let mut sum = vec![0.0_f32; coverage.len()];
    for (sigma, gain) in HALO {
        let mut layer = coverage.clone();
        blur(&mut layer, width, sigma * pixels_per_point);
        sum.iter_mut().zip(&layer).for_each(|(sum, value)| *sum += gain * value);
    }
    let image = ColorImage::new([width, height], sum.into_iter().map(white).collect());
    let texture = context.load_texture("halo", image, TextureOptions::LINEAR);
    (texture, vec2(width as f32, height as f32) / pixels_per_point)
}

/// Three box blurs in each direction, close enough to a Gaussian and independent of its width.
fn blur(image: &mut [f32], width: usize, sigma: f32) {
    let radius = ((sigma * sigma * 4.0 + 1.0).sqrt() / 2.0).round().max(1.0) as usize;
    let height = image.len() / width;
    let mut line = Vec::new();
    for _ in 0..3 {
        for y in 0..height {
            box_blur(image, y * width, 1, width, radius, &mut line);
        }
        for x in 0..width {
            box_blur(image, x, width, height, radius, &mut line);
        }
    }
}

fn box_blur(image: &mut [f32], start: usize, step: usize, count: usize, radius: usize, line: &mut Vec<f32>) {
    line.clear();
    line.extend((0..count).map(|index| image[start + index * step]));
    let at = |index: usize| line.get(index).copied().unwrap_or(0.0);
    let mut sum: f32 = line.iter().take(radius + 1).sum();
    for index in 0..count {
        image[start + index * step] = sum / (2 * radius + 1) as f32;
        sum += at(index + radius + 1);
        if index >= radius {
            sum -= at(index - radius);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_only_adds_and_never_darkens() {
        assert_eq!(glow(Color32::from_rgb(200, 100, 50), 0.5).to_array(), [100, 50, 25, 0]);
        assert_eq!(glow(Color32::WHITE, 4.0).to_array(), [255, 255, 255, 0]);
        assert_eq!(glow(Color32::WHITE, -1.0), Color32::TRANSPARENT);
        assert_eq!(expose([0.0; 3], 1.0), Color32::TRANSPARENT);
        assert!(expose([50.0, 0.0, 0.0], 0.7).r() <= 179);
    }

    #[test]
    fn a_glow_fades_to_nothing_at_its_edge() {
        assert!((falloff(0.0) - 1.0).abs() < 1e-6 && falloff(0.5) < falloff(0.25));
        assert_eq!((falloff(1.0), falloff(1.4)), (0.0, 0.0));
    }

    #[test]
    fn the_blurred_texts_are_limited() {
        let context = Context::default();
        let mut light = None;
        let mut output = context.run_ui(eframe::egui::RawInput::default(), |ui| {
            let light = light.get_or_insert_with(|| Light::new(ui.ctx()));
            for number in 0..200 {
                let text = letters(ui.painter(), &number.to_string(), 12.0, 0.0);
                light.text(ui.painter(), Pos2::ZERO, &text, Color32::WHITE, Color32::WHITE);
            }
        });
        output.textures_delta.clear();
        assert!(light.expect("painted").halo_count() <= HALO_LIMIT);
    }

    #[test]
    fn blurring_spreads_light_without_creating_any() {
        let mut image = vec![0.0; 61 * 61];
        image[30 * 61 + 30] = 1.0;
        blur(&mut image, 61, 4.0);
        assert!((image.iter().sum::<f32>() - 1.0).abs() < 1e-3);
        assert!((image[30 * 61 + 20] - image[40 * 61 + 30]).abs() < 1e-5, "the same in all directions");
    }
}
