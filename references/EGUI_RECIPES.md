# Recipes for egui and eframe

Checked with egui and eframe 0.38.1, glow renderer, Rust 1.97. The complete, tested code is in [the example](../example/README.md);
file names below refer to its `src` directory. Other versions may name things differently, so check the signatures first.

## Light without shaders (`light.rs`)

egui blends premultiplied colors. A color with alpha zero therefore only *adds*:

```rust
pub fn glow(color: Color32, strength: f32) -> Color32 {
    let channel = |value: u8| (f32::from(value) * strength.max(0.0)).round().min(255.0) as u8;
    Color32::from_rgba_premultiplied(channel(color.r()), channel(color.g()), channel(color.b()), 0)
}
```

This works in textured images, meshes, strokes and text. One white 128 x 128 texture with a radial falloff that reaches exactly
zero at its edge is enough for everything:

| Primitive | How |
| --- | --- |
| soft disc, ellipse | `painter.image` with the texture, tinted by `glow(..)` |
| luminous line | one triangle strip along the points; across the line it samples the middle of the texture |
| round line ends | two triangles with the outer half of the texture |
| hot core | the same line or disc again, much narrower, mixed toward white |
| light on a surface | a mesh with about 50 cells along the longer side and one color per vertex |

- Build a line as **one strip with shared corners**. Separate segments overlap in each bend, and with additive colors each
  overlap is a bright knot.
- Sum light in roughly linear values (channel squared) and compress the sum, for example `1 - exp(-x)`. Clipping turns
  overlapping lights into flat white.
- Raise the saturation of light that falls on a dark surface, here by 1.45 around its gray value.

## Glowing text

Copy the laid out glyphs from the font atlas (`context.fonts(|fonts| fonts.image())`) into an own image, blur it, upload it
once, and paint it behind the text, tinted. Two blur layers look right: a rim of about 2 points and a bloom of about 11 points
with twice the gain.

- Blur at `pixels_per_point` resolution and make it part of the cache key, or the bloom is wrong after moving to another
  monitor.
- Round font sizes that depend on the window width to quarter points. A continuous size creates a new texture for every
  pixel of a resize. Limit the cache as well.
- Use `Color32::PLACEHOLDER` in the layout, so that a change of color needs neither a new layout nor a new texture.
- A bundled font needs its license in the product. egui selects the weight of a variable font with `FontTweak::coords`. Append
  the standard fonts to the family for scripts that the display face lacks.

## Controls drawn by hand (`controls.rs`)

```rust
let response = ui.interact(area, control_id("play"), Sense::click());
response.widget_info(|| WidgetInfo::selected(Role::Button, true, playing, "Playing. Stop"));
```

- Derive the identity from a name with `Id::unique`, not from the surrounding `Ui`. It then survives changes of the layout, and tests
  find the control with `context.read_response(control_id("play"))`.
- Make the area larger than the drawing. 40 points or more is comfortable, and neighbors must not overlap.
- Draw keyboard focus yourself; hand-drawn controls have none. Sliders need arrow keys, and
  `set_focus_lock_filter` if left and right shall move the value instead of the focus.
- Animate with `animate_bool_with_time_and_easing` and `animate_value_with_time`. They request frames only until the target is
  reached. Animate a color channel by channel.

## Frames: when to draw (`app.rs`)

This decides the cost far more than any effect.

| Situation | Request |
| --- | --- |
| answer to input | nothing, egui does it |
| live data from another thread | `context.request_repaint_after(Duration::from_micros(1))` |
| a message that disappears, a pending save | `request_repaint_after(remaining time)` |
| permanent decoration, only while visible and wanted | `request_repaint_after(40 ms)` at the end of the pass |
| nothing moves | nothing |

- **`request_repaint()` draws two frames** so that answers to input can settle. A thread that calls it for every change doubles
  the frame rate. Any delay above zero asks for exactly one. In the example this made 61 frames per second out of 30
  changes, and 30 after the correction.
- Choose the pause for decoration a little *longer* than the interval of the live data. The data frames then carry the
  decoration along.
- Advance decoration with a clock of your own that stands still at rest. With the global time everything jumps when a
  resting canvas is touched.
- Let the producer know whether anybody is watching, and let it skip previews and wake-ups otherwise.

## Visible, minimized, hidden

eframe calls `App::logic` always and `App::ui` only when something may be shown. Put commands, tray actions and saving into
`logic`, drawing into `ui`.

```rust
fn canvas_visible(&self, context: &Context) -> bool {
    !self.hidden && context.input(|input| {
        let window = input.raw.viewports.get(&ViewportId::ROOT);
        window.and_then(ViewportInfo::visible) != Some(false)
    })
}
```

- `ViewportInfo::visible` knows minimized and covered windows. It does **not** know that you hid the window with
  `ViewportCommand::Visible(false)`: `App::ui` still runs. Keep your own flag and return before any layout.
- `None` means unknown. Treat it as visible.
- winit 0.30 cannot hide a window on Wayland and does not report covered windows on Windows and Wayland. On a compositing X11
  desktop a covered window also counts as visible. Expect it to keep drawing there.
- While only `logic` runs, input events and time in the context stand still. Use `Instant` for anything that must go on.

## System tray

The example has no tray. ScreenGlow uses `ksni` on Linux and `tray-icon` on Windows and macOS. What mattered:

- The tray lives on another thread or callback. It sends an action through a channel and wakes the context; only `logic`
  acts on it. The remote control in `remote.rs` has the same shape.
- Hide only if a tray host is really there, and show the window again when the host disappears. Otherwise the program is out
  of reach.
- "Show" means visible, not minimized and focused: three commands.
- Put second windows away together with the main window and bring them back with it.
- Create the icon on the thread of the event loop on Windows and macOS.
- macOS may slow down the timers of a program without a visible window. ScreenGlow therefore begins an `NSProcessInfo` activity.
  Its effect has not been verified yet.

## A second window for the settings

`show_viewport_immediate` shares the state without locks. It is drawn together with its parent.

- Call it in every pass while the window is open, also when the main canvas is minimized.
- Compute position and size once, when it opens, and keep the builder constant. Changed values are applied at once and fight
  the user.
- Open it over the middle of the main window, and remember page and size for the next time.
- Set `open = false` on `close_requested()`, and ask the parent for one more frame.
- With the glow renderer `ViewportCommand::Screenshot` is never answered for an immediate window. Take its picture from outside.

## Tests without a window (`tests.rs`)

`Context::run_ui` with a handmade `RawInput` runs the complete interface. A small wrapper gives tests clicks, drags, sizes and the
minimized state, and returns the number of shapes and the requested delay. Tests then state the important rules directly:
"hidden draws zero shapes", "at rest asks for no frame", "one change costs one frame".

- Use `run_logic` for a minimized window, as eframe does.
- Replace the second native window with `Context::set_immediate_viewport_renderer`.
- Call `output.textures_delta.clear()` before dropping the output, or egui panics.
- Let about 40 passes go by before checking "at rest": transitions must end first.

## Other toolkits

Answer these questions for your toolkit before drawing: How is light added instead of painted over? How is text blurred, and how
often? Can a mesh have a color per vertex? Does one request cause one frame? Which of *minimized*, *covered* and *hidden* does
it report on each system, and does it stop drawing by itself? What wakes a hidden program? Can the interface run in a test
without a display?
