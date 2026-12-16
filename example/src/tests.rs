//! The complete interface without a window, a display or a graphics driver.

use std::time::Duration;

use eframe::egui::{self, Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2, ViewportId, vec2};

use crate::app::{Drift, one_frame, settings_window};
use crate::controls::control_id;
use crate::model::{Mood, Settings};

/// What one pass asked of the window system.
struct Pass {
    shapes: usize,
    repaint_after: Duration,
    settings_window: bool,
}

struct Window {
    app: Drift,
    context: Context,
    size: Vec2,
    minimized: bool,
    time: f64,
}

/// More than this between two frames means "at rest".
const REST: Duration = Duration::from_secs(1);

impl Window {
    fn open() -> Self {
        let context = Context::default();
        context.set_embed_viewports(false);
        let app = Drift::new(&context, Settings::default(), None);
        Self { app, context, size: vec2(1100.0, 760.0), minimized: false, time: 0.0 }
    }

    /// One pass as eframe runs it: without a visible window only the logic, otherwise everything.
    fn pass(&mut self, events: Vec<Event>) -> Pass {
        self.time += 0.05;
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            focused: true,
            events,
            ..RawInput::default()
        };
        input.viewports.entry(ViewportId::ROOT).or_default().minimized = Some(self.minimized);
        let app = &mut self.app;
        if self.minimized && !app.settings_open {
            drop(self.context.run_logic(&input, |context| app.tick(context)));
            return Pass { shapes: 0, repaint_after: Duration::MAX, settings_window: false };
        }
        // Stands in for the second native window.
        Context::set_immediate_viewport_renderer(|context, mut viewport| {
            let input = RawInput {
                viewport_id: viewport.ids.this,
                viewports: std::iter::once((viewport.ids.this, egui::ViewportInfo::default())).collect(),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(420.0, 320.0))),
                ..RawInput::default()
            };
            context.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui)).textures_delta.clear();
        });
        let mut output = self.context.run_ui(input, |ui| {
            app.tick(ui.ctx());
            app.draw(ui);
        });
        output.textures_delta.clear();
        Pass {
            shapes: output.shapes.len(),
            repaint_after: output.viewport_output[&ViewportId::ROOT].repaint_delay,
            settings_window: output.viewport_output.contains_key(&settings_window()),
        }
    }

    /// Passes without input, until transitions have ended.
    fn settle(&mut self) -> Pass {
        for _ in 0..40 {
            self.pass(Vec::new());
        }
        self.pass(Vec::new())
    }

    fn middle(&self, control: impl std::hash::Hash + std::fmt::Debug) -> Pos2 {
        self.context.read_response(control_id(control)).expect("a control on the canvas").rect.center()
    }

    fn press(&mut self, position: Pos2, pressed: bool) {
        let modifiers = Modifiers::NONE;
        self.pass(vec![Event::PointerButton { pos: position, button: PointerButton::Primary, pressed, modifiers }]);
    }

    fn click(&mut self, control: &str) {
        self.settle();
        let position = self.middle(control);
        self.pass(vec![Event::PointerMoved(position)]);
        self.press(position, true);
        self.press(position, false);
        self.pass(vec![Event::PointerGone]);
    }
}

#[test]
fn the_controls_do_what_they_show() {
    let mut window = Window::open();
    window.click("play");
    assert!(window.app.engine.is_playing());
    window.click("play");
    assert!(!window.app.engine.is_playing());
    for mood in Mood::ALL {
        window.click(mood.name());
        assert_eq!(window.app.settings.mood, mood);
    }
    window.click("volume");
    assert_eq!(window.app.settings.volume, 0.5, "the middle of the line");
}

#[test]
fn every_control_is_within_reach_in_the_smallest_window() {
    let mut window = Window::open();
    window.size = vec2(560.0, 480.0);
    for mood in [Mood::Hearth, Mood::Rain] {
        window.click(mood.name());
        assert_eq!(window.app.settings.mood, mood);
    }
    let canvas = Rect::from_min_size(Pos2::ZERO, window.size);
    let area = |name: &str| window.context.read_response(control_id(name)).expect("on the canvas").rect;
    let mut right = 0.0;
    for name in Mood::ALL.map(Mood::name).into_iter().chain(["settings"]) {
        assert!(area(name).left() >= right - 0.5, "{name} overlaps its neighbor");
        right = area(name).right();
    }
    for name in ["Rain", "settings", "play", "volume"] {
        assert!(canvas.contains_rect(area(name)), "{name}: {:?}", area(name));
    }
}

#[test]
fn dragging_a_source_to_the_listener_makes_it_louder() {
    let mut window = Window::open();
    window.settle();
    let before = window.app.settings.loudness(1);
    let (from, to) = (
        window.middle(("source", 1_usize)),
        crate::scene::stage(Rect::from_min_size(Pos2::ZERO, window.size)).center(),
    );
    window.pass(vec![Event::PointerMoved(from)]);
    window.press(from, true);
    for step in 1..=10 {
        window.pass(vec![Event::PointerMoved(from.lerp(to, step as f32 / 10.0))]);
    }
    window.press(to, false);
    assert!(window.app.settings.loudness(1) > 2.0 * before);
    assert_eq!(window.app.settings.places[0], Settings::default().places[0], "the others stay");
}

#[test]
fn the_keyboard_moves_a_source_too() {
    let mut window = Window::open();
    window.settle();
    window.context.memory_mut(|memory| memory.request_focus(control_id(("source", 0_usize))));
    let before = window.app.settings.places[0];
    let key = Event::Key {
        key: Key::ArrowRight,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    window.pass(Vec::new());
    window.pass(vec![key]);
    assert!(window.app.settings.places[0][0] > before[0]);
}

#[test]
fn a_playing_canvas_lives_and_a_stopped_one_rests() {
    let mut window = Window::open();
    let stopped = window.settle();
    assert!(stopped.shapes > 20);
    assert!(stopped.repaint_after > REST, "{:?}", stopped.repaint_after);

    window.app.engine.set_playing(true);
    let playing = window.settle();
    assert!(playing.repaint_after < Duration::from_millis(50));

    // Without decoration only the live levels ask for frames, so some passes ask for nothing.
    window.app.settings.calm = true;
    assert!((0..60).any(|_| window.pass(Vec::new()).repaint_after > REST));
}

#[test]
fn a_change_of_the_live_data_costs_one_frame() {
    let mut window = Window::open();
    window.settle();
    one_frame(&window.context);
    let pass = window.pass(Vec::new());
    assert!(pass.repaint_after > REST, "no second frame: {:?}", pass.repaint_after);
}

#[test]
fn nothing_is_drawn_while_nobody_can_see_it() {
    let mut window = Window::open();
    window.app.engine.set_playing(true);
    window.settle();
    assert!(window.app.engine.is_watched());

    window.app.hidden = true;
    let hidden = window.settle();
    assert_eq!(hidden.shapes, 0);
    assert!(hidden.repaint_after > REST, "{:?}", hidden.repaint_after);
    assert!(!window.app.engine.is_watched());
    let steps = window.app.engine.steps();
    std::thread::sleep(Duration::from_millis(250));
    assert!(window.app.engine.steps() > steps, "the work goes on");

    window.app.hidden = false;
    window.minimized = true;
    let drawn = window.app.counters.drawn;
    window.settle();
    assert_eq!(window.app.counters.drawn, drawn);

    window.minimized = false;
    let restored = window.settle();
    assert!(restored.shapes > 20 && restored.repaint_after < Duration::from_millis(50));
}

#[test]
fn a_minimized_canvas_rests_but_hosts_the_settings() {
    let mut window = Window::open();
    window.app.engine.set_playing(true);
    window.click("settings");
    assert!(window.settle().settings_window);
    window.minimized = true;
    let minimized = window.settle();
    assert!(minimized.settings_window);
    assert_eq!(minimized.shapes, 0);
    assert!(minimized.repaint_after > REST);
    window.app.hidden = true;
    assert!(!window.settle().settings_window, "both windows go into the tray");
}

#[test]
fn resizing_reuses_blurred_text() {
    let mut window = Window::open();
    for width in 560..1100 {
        window.size.x = width as f32;
        window.pass(Vec::new());
    }
    // A few steps of size for each of the seven texts, not one for every width.
    assert!(window.app.halos() < 60, "{}", window.app.halos());
}
