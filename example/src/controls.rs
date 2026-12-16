//! The everyday controls, drawn into the canvas as light.
//!
//! Below the drawing each one is an ordinary egui widget: it has a stable identity, an accessible
//! name, keyboard focus and an area larger than what is visible.

use eframe::egui::{
    Color32, CursorIcon, Id, Key, Painter, Pos2, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::fmt::Debug;
use std::hash::Hash;

use crate::light::{glow, letters, mix};
use crate::look::{Attention, LINE, Look, UNLIT, fade};
use crate::model::{Mood, Settings};

/// The identity of a control: the same in every frame, size and layout, and known to tests.
pub fn control_id(name: impl Hash + Debug) -> Id {
    Id::unique(("drift", name))
}

/// What the user asked for that is not a setting.
#[derive(Debug, Default, PartialEq)]
pub struct Asked {
    pub play: Option<bool>,
    pub settings: bool,
}

#[derive(Clone, Copy)]
pub struct Layout {
    canvas: Rect,
    top: f32,
    play: Pos2,
    play_radius: f32,
    volume: Rect,
    gear: Pos2,
}

impl Layout {
    pub fn new(canvas: Rect) -> Self {
        let play = pos2(canvas.center().x, canvas.bottom() - 62.0);
        Self {
            canvas,
            top: canvas.top() + 40.0,
            play,
            play_radius: 24.0,
            volume: Rect::from_center_size(play + vec2(138.0, 0.0), vec2(130.0, 28.0)),
            gear: pos2(canvas.right() - 38.0, canvas.top() + 40.0),
        }
    }
}

pub fn focus_frame(painter: &Painter, rect: Rect) {
    let stroke = Stroke::new(1.0, Color32::from_rgb(150, 190, 255));
    painter.rect_stroke(rect, 8.0, stroke, StrokeKind::Inside);
}

fn control(ui: &Ui, name: &str, area: Rect, sense: Sense, info: impl Fn() -> WidgetInfo) -> Response {
    let response = ui.interact(area, control_id(name), sense);
    response.widget_info(info);
    if response.has_focus() {
        focus_frame(ui.painter(), area);
    }
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn show(ui: &Ui, canvas: Rect, settings: &mut Settings, playing: bool, open: bool, look: Look<'_>) -> Asked {
    let layout = Layout::new(canvas);
    moods(ui, layout, settings, look);
    volume(ui, layout, settings, look);
    Asked { play: play(ui, layout, playing, look).then_some(!playing), settings: gear(ui, layout, open, look) }
}

fn moods(ui: &Ui, layout: Layout, settings: &mut Settings, look: Look<'_>) {
    const GAP: f32 = 42.0;
    let gaps = (Mood::ALL.len() - 1) as f32;
    let painter = ui.painter();
    let names = Mood::ALL.map(|mood| mood.name().to_uppercase());
    // The same space on both sides, so that the row stays centered beside the gear.
    let available = layout.canvas.width() - 2.0 * 76.0;
    let row = |size: f32| names.each_ref().map(|name| letters(painter, name, size, size * 0.18));
    let width = |size: f32| row(size).iter().map(|name| name.size().x).sum::<f32>();
    let full = width(18.0) + GAP * gaps;
    // Quarter points: a continuous size would blur a new bloom for every width of the window.
    let size = (18.0 * (available / full).clamp(0.6, 1.0) * 4.0).round() / 4.0;
    let gap = ((available - width(size)) / gaps).clamp(10.0, GAP);
    let mut left = layout.canvas.center().x - (width(size) + gap * gaps) / 2.0;
    let mut current = None;
    for (mood, name) in Mood::ALL.into_iter().zip(row(size)) {
        let rect = Rect::from_min_size(pos2(left, layout.top - name.size().y / 2.0), name.size());
        let active = settings.mood == mood;
        let response = control(ui, mood.name(), rect.expand2(vec2(gap / 2.0, 12.0)), Sense::click(), || {
            WidgetInfo::selected(Role::RadioButton, true, active, mood.name())
        });
        let attention = Attention::of(&response);
        let on = fade(ui.ctx(), response.id.with("on"), active, 0.35);
        let strength = on * (0.55 + 0.35 * look.lit + 0.10 * look.pulse(0.0)) + 0.26 * attention.hover * (1.0 - on);
        let color = mix(attention.unlit(), mix(Color32::WHITE, look.accent, 0.16), on);
        look.light.text(painter, rect.min, &name, color, glow(look.accent, strength));
        if active {
            current = Some(rect);
        }
        if response.clicked() {
            settings.mood = mood;
        }
        left += name.size().x + gap;
    }
    if let Some(rect) = current {
        // Glides to the chosen mood, and marks it for people who cannot tell the colors apart.
        let glide = |name: &str, value: f32| ui.ctx().animate_value_with_time(control_id(name), value, 0.28);
        let (center, half) = (glide("underline-x", rect.center().x), glide("underline-w", rect.width() / 2.0));
        let y = rect.bottom() + 6.0;
        let line = [pos2(center - half, y), pos2(center + half, y)];
        look.light.line(painter, &line, false, 12.0, |_| glow(look.accent, 0.5));
        look.light.line(painter, &line, false, 2.6, |_| glow(mix(look.accent, Color32::WHITE, 0.5), 0.9));
    }
}

fn play(ui: &Ui, layout: Layout, playing: bool, look: Look<'_>) -> bool {
    let (center, radius) = (layout.play, layout.play_radius);
    let label = if playing { "Playing. Stop" } else { "Stopped. Play" };
    let area = Rect::from_center_size(center, Vec2::splat(2.0 * radius + 26.0));
    let response =
        control(ui, "play", area, Sense::click(), || WidgetInfo::selected(Role::Button, true, playing, label));
    let attention = Attention::of(&response);
    let painter = ui.painter();
    let power = look.lit * (0.86 + 0.14 * look.pulse(0.15)) + 0.20 * attention.hover;
    let radius = radius * if attention.pressed { 0.94 } else { 1.0 };
    look.light.disc(painter, center, radius * 4.0, glow(look.accent, 0.24 * power));
    let core = mix(attention.unlit(), mix(look.accent, Color32::WHITE, 0.62), look.lit);
    let mut ring: Vec<Pos2> = (0..48).map(|step| center + Vec2::angled(step as f32 / 48.0 * TAU) * radius).collect();
    look.light.line(painter, &ring, true, 14.0, |_| glow(look.accent, 0.7 * power));
    look.light.line(painter, &ring, true, 3.4, |_| glow(core, 0.9));
    ring.clear();
    // Triangle and bars: the shape alone tells the state as well.
    let symbol = |points: &[[f32; 2]]| {
        let points: Vec<Pos2> = points.iter().map(|[x, y]| center + vec2(*x, *y) * radius).collect();
        painter.add(Shape::convex_polygon(points, core, Stroke::NONE));
    };
    if playing {
        symbol(&[[-0.32, -0.36], [-0.10, -0.36], [-0.10, 0.36], [-0.32, 0.36]]);
        symbol(&[[0.10, -0.36], [0.32, -0.36], [0.32, 0.36], [0.10, 0.36]]);
    } else {
        symbol(&[[-0.24, -0.40], [0.44, 0.0], [-0.24, 0.40]]);
    }
    let text = letters(painter, if playing { "PLAYING" } else { "STOPPED" }, 12.0, 2.0);
    let below = center + vec2(-text.size().x / 2.0, layout.play_radius + 10.0);
    look.light.text(painter, below, &text, mix(UNLIT, Color32::WHITE, look.lit), glow(look.accent, 0.4 * look.lit));
    response.on_hover_text(label).clicked()
}

fn volume(ui: &Ui, layout: Layout, settings: &mut Settings, look: Look<'_>) {
    let area = layout.volume;
    let line = area.shrink2(vec2(10.0, 0.0));
    let shown = f64::from(settings.volume * 100.0).round();
    let response = control(ui, "volume", area, Sense::click_and_drag(), || WidgetInfo::slider(true, shown, "Volume"));
    if let Some(pointer) = response.interact_pointer_pos()
        && (response.dragged() || response.clicked())
    {
        settings.volume = ((pointer.x - line.left()) / line.width()).clamp(0.0, 1.0);
    }
    if response.has_focus() {
        let pressed = |key| ui.input(|input| f32::from(u8::from(input.key_pressed(key))));
        let step = pressed(Key::ArrowUp) - pressed(Key::ArrowDown);
        settings.volume = (settings.volume + 0.05 * step).clamp(0.0, 1.0);
    }
    settings.volume = (settings.volume * 100.0).round() / 100.0;
    let attention = Attention::of(&response);
    let painter = ui.painter();
    let (left, right) = (line.left_center(), line.right_center());
    let knob = left.lerp(right, settings.volume);
    let color = mix(mix(UNLIT, look.accent, 0.35), look.accent, look.lit);
    painter.line_segment([left, right], Stroke::new(1.4, LINE));
    if knob.x - left.x > 1.0 {
        look.light.line(painter, &[left, knob], false, 9.0, |_| glow(color, 0.18 + 0.42 * look.lit));
        look.light.line(painter, &[left, knob], false, 2.2, |_| glow(color, 0.95));
    }
    look.light.disc(painter, knob, 13.0 + 4.0 * attention.hover, glow(color, 0.35 + 0.45 * attention.hover));
    painter.circle_filled(knob, 3.6 + attention.hover, mix(color, Color32::WHITE, 0.55));
    let text = letters(painter, &format!("Volume {:.0} %", settings.volume * 100.0), 12.0, 0.3);
    painter.galley(area.center_bottom() + vec2(-text.size().x / 2.0, -2.0), text, attention.unlit());
}

fn gear(ui: &Ui, layout: Layout, open: bool, look: Look<'_>) -> bool {
    let area = Rect::from_center_size(layout.gear, Vec2::splat(44.0));
    let response =
        control(ui, "settings", area, Sense::click(), || WidgetInfo::labeled(Role::Button, true, "Settings"));
    let attention = Attention::of(&response);
    let on = fade(ui.ctx(), response.id.with("open"), open, 0.25);
    let turn = 0.4 * attention.hover;
    let teeth: Vec<Pos2> = (0..8)
        .flat_map(|tooth| {
            let middle = TAU * tooth as f32 / 8.0 + turn - FRAC_PI_2;
            [(-0.27, 0.76), (-0.17, 1.0), (0.17, 1.0), (0.27, 0.76)]
                .map(|(angle, radius)| layout.gear + Vec2::angled(middle + angle) * radius * 11.5)
        })
        .collect();
    let painter = ui.painter();
    // One disc of light behind the icon. A glow along every stroke would add up to a star.
    look.light.disc(painter, layout.gear, 30.0, glow(look.accent, 0.55 * on.max(attention.hover)));
    let stroke = Stroke::new(1.5, mix(attention.unlit(), mix(Color32::WHITE, look.accent, 0.3), on));
    painter.add(Shape::closed_line(teeth, stroke));
    painter.circle_stroke(layout.gear, 4.2, stroke);
    response.on_hover_text("Settings").clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::stage;

    #[test]
    fn the_controls_stay_clear_of_the_scene_and_each_other_at_every_size() {
        for size in [vec2(560.0, 480.0), vec2(800.0, 600.0), vec2(1100.0, 760.0), vec2(2560.0, 1400.0)] {
            let canvas = Rect::from_min_size(Pos2::ZERO, size);
            let layout = Layout::new(canvas);
            let stage = stage(canvas);
            assert!(layout.top + 20.0 < stage.top(), "{size:?}");
            assert!(layout.play.y - layout.play_radius - 13.0 > stage.bottom(), "{size:?}");
            assert!(layout.play.y + layout.play_radius + 26.0 < canvas.bottom(), "{size:?}");
            assert!(layout.play.x + layout.play_radius + 13.0 < layout.volume.left(), "{size:?}");
            assert!(canvas.contains_rect(layout.volume), "{size:?}");
        }
    }
}
