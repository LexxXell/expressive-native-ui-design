//! The main picture: the listener, and the sounds around them as lights.
//!
//! The picture is the state. A source shines as strongly as it is heard, so dragging it closer is the
//! volume control and its own feedback.

use eframe::egui::{
    Color32, CursorIcon, Key, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, vec2,
};
use std::f32::consts::TAU;

use crate::controls::{control_id, focus_frame};
use crate::engine::SOURCES;
use crate::light::{expose, glow, letters, mix};
use crate::look::{Attention, GLASS, LINE, Look, UNLIT};
use crate::model::Settings;

/// The square in the middle of the canvas that the controls leave to the scene.
pub fn stage(canvas: Rect) -> Rect {
    let free = Rect::from_min_max(canvas.min + vec2(24.0, 76.0), canvas.max - vec2(24.0, 124.0));
    Rect::from_center_size(free.center(), Vec2::splat(free.width().min(free.height()).max(120.0)))
}

fn place(stage: Rect, [x, y]: [f32; 2]) -> Pos2 {
    stage.min + vec2(x, y) * stage.size()
}

/// Shows the scene and returns whether the user moved a source.
pub fn show(ui: &mut Ui, canvas: Rect, settings: &mut Settings, levels: [f32; SOURCES], look: Look<'_>) -> bool {
    let stage = stage(canvas);
    let before = settings.places;
    let responses: [Response; SOURCES] = std::array::from_fn(|index| source_control(ui, stage, settings, index));
    let painter = ui.painter();
    background(painter, canvas, look);
    let strength: [f32; SOURCES] = std::array::from_fn(|index| settings.loudness(index) * levels[index] * look.lit);
    floor(painter, stage, settings, strength, look);
    rings(painter, stage, look);
    for (index, response) in responses.iter().enumerate() {
        source(painter, stage, settings, index, strength[index], Attention::of(response), look);
        if response.has_focus() {
            focus_frame(painter, response.rect);
        }
    }
    settings.places != before
}

fn source_control(ui: &Ui, stage: Rect, settings: &mut Settings, index: usize) -> Response {
    let name = settings.mood.sources()[index];
    let area = |settings: &Settings| Rect::from_center_size(place(stage, settings.places[index]), Vec2::splat(52.0));
    let response = ui.interact(area(settings), control_id(("source", index)), Sense::click_and_drag());
    let mut step = response.drag_delta() / stage.size();
    if response.clicked() {
        response.request_focus();
    }
    if response.has_focus() {
        // Arrow keys move the source instead of the focus.
        ui.memory_mut(|memory| {
            let keys =
                eframe::egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            memory.set_focus_lock_filter(response.id, keys);
        });
        let pressed = |key| ui.input(|input| f32::from(u8::from(input.key_pressed(key))));
        step +=
            vec2(pressed(Key::ArrowRight) - pressed(Key::ArrowLeft), pressed(Key::ArrowDown) - pressed(Key::ArrowUp))
                * 0.04;
    }
    let [x, y] = &mut settings.places[index];
    (*x, *y) = ((*x + step.x).clamp(0.04, 0.96), (*y + step.y).clamp(0.04, 0.96));
    let loudness = f64::from(settings.loudness(index) * 100.0).round();
    response.widget_info(|| WidgetInfo::slider(true, loudness, format!("{name}, percent heard")));
    response.on_hover_cursor(CursorIcon::Grab)
}

/// Large, slow, barely visible clouds: the canvas is not flat black even where nothing happens.
fn background(painter: &Painter, canvas: Rect, look: Look<'_>) {
    let drift = |period: f32, phase: f32| ((look.time / period + phase) * TAU).sin() * 0.035;
    for (center, radii, strength, period, phase) in
        [(vec2(0.12, 0.10), vec2(0.62, 0.80), 0.085, 47.0, 0.0), (vec2(0.94, 0.94), vec2(0.66, 0.85), 0.060, 61.0, 0.3)]
    {
        let center = canvas.min + (center + vec2(drift(period, phase), drift(period * 1.3, phase))) * canvas.size();
        let color = if phase == 0.0 { look.accent } else { look.shade(3) };
        look.light.ellipse(painter, center, radii * canvas.size(), glow(color, strength * (0.4 + 0.6 * look.lit)));
    }
}

/// The light that the sources cast on the floor, evaluated per vertex of a round mesh.
fn floor(painter: &Painter, stage: Rect, settings: &Settings, strength: [f32; SOURCES], look: Look<'_>) {
    const RINGS: u32 = 22;
    const STEPS: u32 = 72;
    if look.lit == 0.0 {
        return;
    }
    let sources: [(Vec2, [f32; 3]); SOURCES] = std::array::from_fn(|index| {
        let [red, green, blue, _] = look.shade(index).to_array();
        // Squared: roughly linear light, which is what adds up. More saturated than the source
        // itself, because pale light on a dark floor looks like fog.
        let light = [red, green, blue].map(|value| (f32::from(value) / 255.0).powi(2));
        let gray = light.iter().sum::<f32>() / 3.0;
        let color = light.map(|value| (gray + (value - gray) * 1.45).max(0.0) * 1.25 * strength[index]);
        (Vec2::from(settings.places[index]), color)
    });
    let at = |point: Vec2, edge: f32| {
        let mut sum = [0.0; 3];
        for (position, color) in &sources {
            let near = 1.0 / (1.0 + (point - *position).length_sq() / 0.012);
            (0..3).for_each(|channel| sum[channel] += color[channel] * near);
        }
        // Fades out toward the rim, so the round mesh has no visible border.
        expose(sum, 0.72 * (1.0 - edge * edge * edge))
    };
    let mut mesh = Mesh::default();
    mesh.colored_vertex(stage.center(), at(Vec2::splat(0.5), 0.0));
    for ring in 1..=RINGS {
        for step in 0..STEPS {
            let edge = ring as f32 / RINGS as f32;
            let point = Vec2::splat(0.5) + Vec2::angled(step as f32 / STEPS as f32 * TAU) * 0.62 * edge;
            mesh.colored_vertex(stage.min + point * stage.size(), at(point, edge));
        }
    }
    let vertex = |ring: u32, step: u32| if ring == 0 { 0 } else { 1 + (ring - 1) * STEPS + step % STEPS };
    for ring in 0..RINGS {
        for step in 0..STEPS {
            let (a, b) = (vertex(ring, step), vertex(ring, step + 1));
            let (c, d) = (vertex(ring + 1, step), vertex(ring + 1, step + 1));
            mesh.add_triangle(a, c, d);
            if ring > 0 {
                mesh.add_triangle(a, d, b);
            }
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Quiet lines of equal distance, and the listener. The lines are light as well: an opaque line
/// would turn into a dark one wherever the floor below it is lit.
fn rings(painter: &Painter, stage: Rect, look: Look<'_>) {
    let center = stage.center();
    for (ring, strength) in [(0.14, 0.75), (0.28, 0.5), (0.42, 0.3)] {
        painter.circle_stroke(center, ring * stage.width(), Stroke::new(1.0, glow(LINE, strength)));
    }
    let core = mix(UNLIT, Color32::WHITE, look.lit);
    look.light.disc(painter, center, 34.0, glow(look.accent, 0.10 + 0.35 * look.lit));
    look.light.disc(painter, center, 8.0, glow(core, 0.9));
}

fn source(
    painter: &Painter,
    stage: Rect,
    settings: &Settings,
    index: usize,
    strength: f32,
    attention: Attention,
    look: Look<'_>,
) {
    let center = place(stage, settings.places[index]);
    let color = look.shade(index);
    let heard = (strength / settings.volume.max(0.05)).clamp(0.0, 1.0);
    // The sound on its way: strong at the source, gone at the listener.
    let way: Vec<Pos2> = (0..=12).map(|step| center.lerp(stage.center(), 0.9 * step as f32 / 12.0)).collect();
    look.light.line(painter, &way, false, 5.0, |step| glow(color, 0.55 * heard * (1.0 - step as f32 / 12.0)));
    // Unlit glass that disappears in its own light. A source that is not heard must not look lit.
    let breath = 0.92 + 0.08 * look.pulse(index as f32 * 0.31);
    let glass = 1.0 - heard.sqrt().min(1.0);
    painter.circle_filled(center, 10.0, GLASS.gamma_multiply(glass));
    let rim = mix(LINE, color, heard.max(attention.hover));
    painter.circle_stroke(center, 10.0, Stroke::new(1.2, rim.gamma_multiply(glass.max(attention.hover))));
    look.light.disc(painter, center, 24.0 + 34.0 * heard, glow(color, 0.95 * heard * breath + 0.22 * attention.hover));
    look.light.disc(painter, center, 11.0, glow(mix(color, Color32::WHITE, 0.6 * heard), heard.sqrt()));
    let name = letters(painter, settings.mood.sources()[index], 13.5, 0.4);
    let below = center + vec2(-name.size().x / 2.0, 17.0);
    // Captions stand on the lit floor, so they are brighter while it is lit, also the quiet ones.
    let caption = mix(attention.unlit(), Color32::WHITE, 0.45 * look.lit + 0.45 * heard);
    look.light.text(painter, below, &name, caption, Color32::TRANSPARENT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    #[test]
    fn the_stage_is_a_square_inside_the_canvas() {
        for size in [vec2(560.0, 480.0), vec2(1100.0, 760.0), vec2(2560.0, 1400.0)] {
            let canvas = Rect::from_min_size(pos2(0.0, 0.0), size);
            let stage = stage(canvas);
            assert!(canvas.contains_rect(stage), "{size:?}");
            assert!((stage.width() - stage.height()).abs() < 0.01);
        }
    }
}
