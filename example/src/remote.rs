//! A development remote: commands on standard input, for scripted inspection on any system.
//!
//! It also stands in for a system tray icon, which likewise lives on another thread, sends an action
//! and wakes the application. It does not replace a check with a real pointer.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui::{ColorImage, Context, ScreenshotCallback, ViewportCommand, vec2};

use crate::app::Drift;
use crate::model::Mood;

pub const HELP: &str = "play | stop | hide | show | minimize | settings | calm on|off | mood NAME | size WIDTH HEIGHT \
| shot FILE.png | stats | quit";

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Play(bool),
    Hidden(bool),
    Minimize,
    Settings,
    Calm(bool),
    Mood(Mood),
    Size(f32, f32),
    /// A picture of the canvas. eframe 0.38 with the glow renderer never answers the same request for an
    /// immediate second window, so that one needs a picture from outside.
    Shot(PathBuf),
    Stats,
    Quit,
}

pub fn parse(line: &str) -> Option<Command> {
    let (word, rest) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
    Some(match word {
        "play" => Command::Play(true),
        "stop" => Command::Play(false),
        "hide" => Command::Hidden(true),
        "show" => Command::Hidden(false),
        "minimize" => Command::Minimize,
        "settings" => Command::Settings,
        "calm" => Command::Calm(rest != "off"),
        "mood" => Command::Mood(Mood::ALL.into_iter().find(|mood| mood.name().eq_ignore_ascii_case(rest))?),
        "size" => {
            let (width, height) = rest.split_once(' ')?;
            Command::Size(width.parse().ok()?, height.parse().ok()?)
        }
        "shot" if !rest.is_empty() => Command::Shot(rest.into()),
        "stats" => Command::Stats,
        "quit" => Command::Quit,
        _ => return None,
    })
}

/// Reads commands on a thread of its own and wakes the application for each.
pub fn listen(context: Context) -> Receiver<Command> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines().map_while(Result::ok) {
            let Some(command) = parse(&line) else {
                eprintln!("unknown command {line:?}; known: {HELP}");
                continue;
            };
            if sender.send(command).is_err() {
                return;
            }
            context.request_repaint();
        }
    });
    receiver
}

pub fn apply(app: &mut Drift, context: &Context, command: Command) {
    match command {
        Command::Play(play) => app.engine.set_playing(play),
        Command::Hidden(hidden) => app.set_hidden(context, hidden),
        Command::Minimize => context.send_viewport_cmd(ViewportCommand::Minimized(true)),
        Command::Settings => app.open_settings(context),
        Command::Calm(calm) => app.settings.calm = calm,
        Command::Mood(mood) => app.settings.mood = mood,
        Command::Size(width, height) => context.send_viewport_cmd(ViewportCommand::InnerSize(vec2(width, height))),
        Command::Shot(path) => {
            let save = ScreenshotCallback::new(move |image| match save(&image, &path) {
                Ok(()) => println!("shot {}", path.display()),
                Err(error) => eprintln!("{}: {error}", path.display()),
            });
            context.send_viewport_cmd(ViewportCommand::Screenshot(save));
        }
        Command::Stats => println!(
            "stats drawn={} logic={} engine={} hidden={}",
            app.counters.drawn,
            app.counters.logic,
            app.engine.steps(),
            app.hidden
        ),
        Command::Quit => context.send_viewport_cmd(ViewportCommand::Close),
    }
}

fn save(image: &ColorImage, path: &std::path::Path) -> image::ImageResult<()> {
    let [width, height] = image.resolution().map(|side| u32::try_from(side).expect("a window is not that large"));
    image::save_buffer(path, image.as_raw(), width, height, image::ColorType::Rgba8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_are_understood_or_refused() {
        assert_eq!(parse(" mood night "), Some(Command::Mood(Mood::Night)));
        assert_eq!(parse("size 560 480"), Some(Command::Size(560.0, 480.0)));
        assert_eq!(parse("shot a b.png"), Some(Command::Shot("a b.png".into())));
        for line in ["", "dance", "size 5", "shot", "mood jazz"] {
            assert_eq!(parse(line), None, "{line:?}");
        }
    }
}
