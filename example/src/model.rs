//! What the application is about, without a word about its appearance.

use crate::engine::SOURCES;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Rain,
    Forest,
    Ocean,
    Night,
    Hearth,
}

impl Mood {
    pub const ALL: [Self; 5] = [Self::Rain, Self::Forest, Self::Ocean, Self::Night, Self::Hearth];

    pub fn name(self) -> &'static str {
        match self {
            Self::Rain => "Rain",
            Self::Forest => "Forest",
            Self::Ocean => "Ocean",
            Self::Night => "Night",
            Self::Hearth => "Hearth",
        }
    }

    pub fn sources(self) -> [&'static str; SOURCES] {
        match self {
            Self::Rain => ["Roof", "Thunder", "Gutter", "Wind"],
            Self::Forest => ["Birds", "Leaves", "Creek", "Wind"],
            Self::Ocean => ["Surf", "Gulls", "Harbor", "Wind"],
            Self::Night => ["Crickets", "Owl", "Frogs", "Wind"],
            Self::Hearth => ["Fire", "Kettle", "Clock", "Wind"],
        }
    }
}

/// Everything the user can change.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub mood: Mood,
    pub volume: f32,
    /// Where each source is around the listener, in a square from 0 to 1. The listener is its center.
    pub places: [[f32; 2]; SOURCES],
    /// No movement that is only decoration.
    pub calm: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mood: Mood::Rain,
            volume: 0.7,
            places: [[0.30, 0.34], [0.80, 0.20], [0.64, 0.70], [0.14, 0.80]],
            calm: false,
        }
    }
}

impl Settings {
    /// How loud a source is at the listener: the closer, the louder.
    pub fn loudness(&self, source: usize) -> f32 {
        let [x, y] = self.places[source];
        let distance = (x - 0.5).hypot(y - 0.5) / 0.28;
        self.volume / (1.0 + distance * distance)
    }
}
