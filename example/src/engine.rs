//! Stands in for the part of an application that keeps working without a window.
//!
//! It produces live levels 30 times per second and wakes the interface only while somebody can see
//! them. A real engine would play sound, drive hardware or follow a process here.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const SOURCES: usize = 4;
const PERIOD: Duration = Duration::from_millis(33);

#[derive(Default)]
struct Shared {
    playing: AtomicBool,
    watched: AtomicBool,
    quit: AtomicBool,
    steps: AtomicU64,
    levels: Mutex<[f32; SOURCES]>,
}

pub struct Engine {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl Engine {
    /// `wake` asks the interface for a frame; it is called only while the engine is watched.
    pub fn start(wake: impl Fn() + Send + 'static) -> Self {
        let shared = Arc::new(Shared::default());
        let thread = std::thread::spawn({
            let shared = Arc::clone(&shared);
            move || run(&shared, &wake)
        });
        Self { shared, thread: Some(thread) }
    }

    pub fn set_playing(&self, playing: bool) {
        self.shared.playing.store(playing, Ordering::Relaxed);
        self.unpark();
    }

    pub fn is_playing(&self) -> bool {
        self.shared.playing.load(Ordering::Relaxed)
    }

    /// Tells the engine whether anybody can see its levels.
    pub fn set_watched(&self, watched: bool) {
        self.shared.watched.store(watched, Ordering::Relaxed);
    }

    #[cfg(test)]
    pub fn is_watched(&self) -> bool {
        self.shared.watched.load(Ordering::Relaxed)
    }

    pub fn levels(&self) -> [f32; SOURCES] {
        *self.shared.levels.lock().expect("the engine does not panic")
    }

    /// How often the engine has worked; it goes on while the window is hidden.
    pub fn steps(&self) -> u64 {
        self.shared.steps.load(Ordering::Relaxed)
    }

    fn unpark(&self) {
        if let Some(thread) = &self.thread {
            thread.thread().unpark();
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.shared.quit.store(true, Ordering::Relaxed);
        self.unpark();
        if let Some(thread) = self.thread.take() {
            let _ended = thread.join();
        }
    }
}

fn run(shared: &Shared, wake: &impl Fn()) {
    let start = Instant::now();
    while !shared.quit.load(Ordering::Relaxed) {
        if !shared.playing.load(Ordering::Relaxed) {
            // Nothing to do: sleeps until `set_playing`, without a timer.
            std::thread::park();
            continue;
        }
        let time = start.elapsed().as_secs_f32();
        let levels = std::array::from_fn(|index| {
            let phase = index as f32 * 1.7;
            0.72 + 0.18 * (time * (0.9 + 0.23 * index as f32) + phase).sin() + 0.10 * (time * 2.7 + phase).sin()
        });
        *shared.levels.lock().expect("the interface does not panic") = levels;
        shared.steps.fetch_add(1, Ordering::Relaxed);
        if shared.watched.load(Ordering::Relaxed) {
            wake();
        }
        std::thread::sleep(PERIOD);
    }
}
