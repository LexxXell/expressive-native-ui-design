//! The application: what runs with and without a window, and when a frame is drawn.

use std::sync::mpsc::Receiver;
use std::time::Duration;

use eframe::egui::{
    self, Color32, Context, Frame, RichText, Ui, ViewportBuilder, ViewportCommand, ViewportId, ViewportInfo,
};

use crate::controls;
use crate::engine::Engine;
use crate::light::Light;
use crate::look::{CANVAS, Look, apply_style};
use crate::model::Settings;
use crate::remote::{self, Command};
use crate::scene;

/// Pause between frames that only carry decoration. A little longer than the 33 ms between live
/// levels: while those arrive, they bring the decoration along instead of alternating with it.
const DECORATION_FRAME: Duration = Duration::from_millis(40);

/// What the application did so far, for measurements.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Counters {
    /// Frames in which the canvas was drawn.
    pub drawn: u64,
    /// Calls of the logic, drawn or not.
    pub logic: u64,
}

pub struct Drift {
    pub settings: Settings,
    pub engine: Engine,
    pub settings_open: bool,
    /// Hidden by the application itself, as into the system tray.
    pub hidden: bool,
    pub counters: Counters,
    light: Light,
    commands: Option<Receiver<Command>>,
    /// Seconds of decorative movement; see [`Look::time`].
    time: f32,
}

/// Asks for one frame, from any thread. `request_repaint` draws two, so that answers to input can
/// settle; live data would be drawn twice as often as it changes.
pub fn one_frame(context: &Context) {
    context.request_repaint_after(Duration::from_micros(1));
}

pub fn settings_window() -> ViewportId {
    ViewportId::from_hash_of("settings")
}

impl Drift {
    pub fn new(context: &Context, settings: Settings, commands: Option<Receiver<Command>>) -> Self {
        apply_style(context);
        let window = context.clone();
        Self {
            settings,
            engine: Engine::start(move || one_frame(&window)),
            settings_open: false,
            hidden: false,
            counters: Counters::default(),
            light: Light::new(context),
            commands,
            time: 0.0,
        }
    }

    /// Whether anybody can see the canvas. The toolkit knows about minimized and, on some systems,
    /// covered windows. That the application hid the window only the application knows.
    pub fn canvas_visible(&self, context: &Context) -> bool {
        !self.hidden
            && context.input(|input| {
                let window = input.raw.viewports.get(&ViewportId::ROOT);
                window.and_then(ViewportInfo::visible) != Some(false)
            })
    }

    pub fn set_hidden(&mut self, context: &Context, hidden: bool) {
        if self.hidden != hidden {
            self.hidden = hidden;
            context.send_viewport_cmd(ViewportCommand::Visible(!hidden));
            if !hidden {
                context.send_viewport_cmd(ViewportCommand::Minimized(false));
                context.send_viewport_cmd(ViewportCommand::Focus);
            }
        }
    }

    /// Runs whether or not anything is visible. Nothing here asks for another frame by itself.
    pub fn tick(&mut self, context: &Context) {
        self.counters.logic += 1;
        let commands: Vec<Command> = self.commands.iter().flat_map(Receiver::try_iter).collect();
        for command in commands {
            remote::apply(self, context, command);
        }
        self.engine.set_watched(self.canvas_visible(context));
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        let context = ui.ctx().clone();
        // A hidden window still gets passes, and a minimized one hosts the settings window. Neither
        // shows the canvas, so it is neither laid out nor painted nor animated.
        if self.canvas_visible(&context) {
            self.counters.drawn += 1;
            egui::CentralPanel::default().frame(Frame::new().fill(CANVAS)).show(ui, |ui| self.canvas(ui));
            if self.moving() {
                context.request_repaint_after(DECORATION_FRAME);
            }
        }
        self.show_settings(&context);
    }

    /// Whether the canvas decorates itself. A stopped canvas comes to rest and costs nothing.
    fn moving(&self) -> bool {
        self.engine.is_playing() && !self.settings.calm
    }

    fn canvas(&mut self, ui: &mut Ui) {
        if self.moving() {
            self.time += ui.input(|input| input.unstable_dt).min(0.1);
        }
        let playing = self.engine.is_playing();
        let look = Look::now(ui.ctx(), &self.light, &self.settings, playing, self.time);
        let canvas = ui.max_rect();
        scene::show(ui, canvas, &mut self.settings, self.engine.levels(), look);
        let asked = controls::show(ui, canvas, &mut self.settings, playing, self.settings_open, look);
        if let Some(play) = asked.play {
            self.engine.set_playing(play);
            ui.ctx().request_repaint();
        }
        if asked.settings {
            self.open_settings(ui.ctx());
        }
    }

    #[cfg(test)]
    pub fn halos(&self) -> usize {
        self.light.halo_count()
    }

    pub fn open_settings(&mut self, context: &Context) {
        if std::mem::replace(&mut self.settings_open, true) {
            context.send_viewport_cmd_to(settings_window(), ViewportCommand::Focus);
        }
        context.request_repaint();
    }

    /// The technical options, in a native window that exists only while it is open.
    fn show_settings(&mut self, context: &Context) {
        if !self.settings_open || self.hidden {
            return;
        }
        let window = ViewportBuilder::default().with_title("Drift Settings").with_inner_size([420.0, 320.0]);
        context.show_viewport_immediate(settings_window(), window, |ui, _class| {
            if ui.input(|input| input.viewport().close_requested()) {
                self.settings_open = false;
                context.request_repaint_of(ViewportId::ROOT);
                return;
            }
            let frame = Frame::central_panel(ui.style()).inner_margin(16);
            egui::CentralPanel::default().frame(frame).show(ui, |ui| self.settings_contents(ui));
        });
    }

    fn settings_contents(&mut self, ui: &mut Ui) {
        ui.heading("Settings");
        ui.add_space(8.0);
        ui.checkbox(&mut self.settings.calm, "Calm: no decorative movement");
        ui.add_space(8.0);
        egui::Grid::new("sources").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
            for (index, name) in self.settings.mood.sources().into_iter().enumerate() {
                ui.label(name);
                ui.label(RichText::new(format!("{:.0} % heard", self.settings.loudness(index) * 100.0)).monospace());
                ui.end_row();
            }
        });
        ui.add_space(8.0);
        if ui.button("Reset places").clicked() {
            self.settings.places = Settings::default().places;
        }
    }
}

impl eframe::App for Drift {
    fn logic(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        self.tick(context);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }

    /// The color before the first frame: without it, a dark window starts with a flash.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        Color32::to_normalized_gamma_f32(CANVAS)
    }
}
