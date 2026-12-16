# Drift, the worked example

A silent mock of an ambient sound mixer. Four sounds surround a listener; the closer a sound, the louder and brighter. The
subject differs from the case study on purpose: use the structure, not the look.

```sh
cargo test                        # the complete interface without a window
cargo run --release               # click play, drag the lights
cargo run --release -- --remote   # reads commands from standard input; type any word for the list
```

Needs Rust 1.95 or later and, on Linux, X11 or XWayland with OpenGL. The first build downloads the packages in `Cargo.lock` from
crates.io. Nothing is stored, sent or played.

| File | Shows |
| --- | --- |
| `light.rs` | additive glow, disc, line, blurred text, tone curve |
| `look.rs` | palette, one accent per mood, transitions, own clock for decoration |
| `scene.rs` | the picture as state and as control |
| `controls.rs` | layout by size, hand-drawn accessible controls |
| `engine.rs` | work that continues without a window and knows whether it is watched |
| `app.rs` | visibility, frame requests, hiding, settings window |
| `remote.rs` | scripted inspection and self-made screenshots; same shape as a tray icon |
| `tests.rs` | clicks, drags, smallest size, hidden, minimized, at rest |

To start your own project, take `light.rs`, the frame handling of `app.rs` and the `Window` helper of `tests.rs`, and write a new `scene.rs`.

Left out: a tray icon, stored settings, sound.
