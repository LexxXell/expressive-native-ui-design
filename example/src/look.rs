//! Colors, and how the interface looks at one moment.

use eframe::egui::{Color32, Context, FontId, Id, TextStyle, Theme, emath::easing, epaint::Hsva};

use crate::light::{Light, mix};
use crate::model::{Mood, Settings};

pub const CANVAS: Color32 = Color32::from_rgb(6, 8, 13);
/// Letters, icons and glass that are not lit: readable on the canvas, but clearly off.
pub const UNLIT: Color32 = Color32::from_rgb(118, 133, 156);
pub const GLASS: Color32 = Color32::from_rgb(38, 46, 60);
pub const LINE: Color32 = Color32::from_rgb(70, 86, 110);
pub const BRIGHT: Color32 = Color32::from_rgb(232, 240, 250);

/// Seconds. The state itself always changes at once; only its picture follows.
const HOVER: f32 = 0.16;
const MOOD: f32 = 0.35;
const PLAY: f32 = 0.8;

/// The forms of the settings window: quieter than the canvas, but of the same family.
pub fn apply_style(context: &Context) {
    // Always dark: a light system theme must not switch half of the colors.
    context.set_theme(Theme::Dark);
    context.all_styles_mut(|style| {
        let visuals = &mut style.visuals;
        visuals.panel_fill = Color32::from_rgb(15, 19, 26);
        visuals.extreme_bg_color = Color32::from_rgb(9, 12, 16);
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(30, 38, 50);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 38, 50);
        visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(190, 200, 214);
        style.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
    });
}

/// One neon color per mood. Only the current one is ever on the screen.
fn accent(mood: Mood) -> Color32 {
    match mood {
        Mood::Rain => Color32::from_rgb(92, 160, 255),
        Mood::Forest => Color32::from_rgb(96, 226, 146),
        Mood::Ocean => Color32::from_rgb(46, 222, 214),
        Mood::Night => Color32::from_rgb(172, 116, 255),
        Mood::Hearth => Color32::from_rgb(255, 170, 84),
    }
}

#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub light: &'a Light,
    pub accent: Color32,
    /// 0 stopped, 1 playing, and everything between while it changes.
    pub lit: f32,
    /// Seconds of decorative movement so far. It stands still while the canvas rests, so nothing
    /// jumps when it moves again.
    pub time: f32,
}

impl<'a> Look<'a> {
    pub fn now(context: &Context, light: &'a Light, settings: &Settings, playing: bool, time: f32) -> Self {
        let target = accent(settings.mood);
        let channel = |index: usize| {
            let value = f32::from(target.to_array()[index]);
            let id = Id::unique(("accent", index));
            context.animate_value_with_time(id, value, MOOD).round().clamp(0.0, 255.0) as u8
        };
        Self {
            light,
            accent: Color32::from_rgb(channel(0), channel(1), channel(2)),
            lit: fade(context, Id::unique("lit"), playing, PLAY),
            time,
        }
    }

    /// A neighbor of the accent, so that several lights stay one family.
    pub fn shade(&self, index: usize) -> Color32 {
        let mut color = Hsva::from(self.accent);
        color.h = (color.h + [0.0, 0.07, -0.06, 0.13][index % 4]).rem_euclid(1.0);
        color.into()
    }

    /// A slow pulse between 0 and 1. The phase keeps neighbors from moving together.
    pub fn pulse(&self, phase: f32) -> f32 {
        0.5 + 0.5 * ((self.time / 5.5 + phase) * std::f32::consts::TAU).sin()
    }
}

pub fn fade(context: &Context, id: Id, on: bool, seconds: f32) -> f32 {
    context.animate_bool_with_time_and_easing(id, on, seconds, easing::cubic_in_out)
}

/// How a control answers to the pointer and the keyboard.
#[derive(Clone, Copy)]
pub struct Attention {
    pub hover: f32,
    pub pressed: bool,
}

impl Attention {
    pub fn of(response: &eframe::egui::Response) -> Self {
        let near = response.hovered() || response.has_focus() || response.dragged();
        Self {
            hover: fade(&response.ctx, response.id.with("hover"), near, HOVER),
            pressed: response.is_pointer_button_down_on(),
        }
    }

    pub fn unlit(self) -> Color32 {
        if self.pressed { Color32::WHITE } else { mix(UNLIT, BRIGHT, self.hover) }
    }
}
