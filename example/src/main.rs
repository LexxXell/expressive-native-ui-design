//! Drift: a silent mock of an ambient sound mixer. See the README next to this package.

// Sizes, phases and colors move between small integers and f32 all the time in drawing code.
#![allow(clippy::cast_possible_truncation, clippy::cast_precision_loss, clippy::cast_sign_loss)]

mod app;
mod controls;
mod engine;
mod light;
mod look;
mod model;
mod remote;
mod scene;
#[cfg(test)]
mod tests;

use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| arguments.iter().any(|argument| argument == flag);
    if has("--help") || arguments.iter().any(|argument| argument != "--play" && argument != "--remote") {
        println!("drift [--play] [--remote]\n--remote reads commands from standard input: {}", remote::HELP);
        return Ok(());
    }
    let (play, remote) = (has("--play"), has("--remote"));
    let window = ViewportBuilder::default()
        .with_title("Drift")
        .with_inner_size([1100.0, 760.0])
        .with_min_inner_size([560.0, 480.0]);
    let options = eframe::NativeOptions { viewport: window, ..Default::default() };
    eframe::run_native(
        "drift",
        options,
        Box::new(move |creation| {
            let commands = remote.then(|| remote::listen(creation.egui_ctx.clone()));
            let app = app::Drift::new(&creation.egui_ctx, model::Settings::default(), commands);
            app.engine.set_playing(play);
            Ok(Box::new(app))
        }),
    )
}
