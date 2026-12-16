# Evidence: the example

Observed on 2026-12-16 while this package was written. One computer: Linux 7.0, X11 servers without a screen, GeForce RTX 3070 Ti, Rust 1.97.1, egui and eframe
0.38.1. The pictures are not included, because packages contain text only; the commands below recreate them.

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt --check`, `cargo clippy --all-targets` | clean |
| `cargo test` | 16 passed, 0 failed |
| started on an invisible display, all five moods, at rest, 560 x 480, 200 % density, settings window | looked at, whole and enlarged |
| real pointer events: drag a light, choose a mood, open, close and reopen the settings | worked |
| hidden and shown with the settings open | both windows disappear and return |
| `cargo check` for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` | compiles; never started there |
| the commands at the end of this page in a fresh checkout | same test result, picture taken, 81 - 82 % in software |

## What the method found here

1. First picture, reduced: looked finished. Enlarged three times: a dark ring around bright lights, fog on the floor with captions
   drowning in it, and thin circles that turned dark on the lit floor. All three had been seen in the case study before, were
   corrected with the same means, and were gone in the next picture.
2. The frame counter showed 61 frames per second for 30 changes of data. The reason was `request_repaint()`; the correction is in
   `app.rs`. The case study had this solution in its code, but not in any of its documents.
3. A screenshot of the settings window never arrived. The renderer does not answer this request for immediate windows. The command
   was removed from the remote.
4. Deliberate defects showed that the limit of the text cache and the shrinking of the mood row were not tested.

## Frames per second, from the counter of the application

| State | Drawn | Work in the background |
| --- | --- | --- |
| playing, `request_repaint()` per change | 60.9 | 30.4 |
| playing, one frame per change | 30.6 | 30.2 |
| playing, hidden | 0.0 | 30.2 |
| stopped, visible | 0.4 (the two questions for the counter) | 0.0 |

## Cost, from `tools/measure.py`, two rounds of 12 s, window 1100 x 760

| State | Graphics driver | Software rendering |
| --- | --- | --- |
| playing, visible | 3.2 - 3.3 % | 81.5 - 82.2 % |
| playing, visible, two frames per change | 5.7 % | not measured |
| playing, hidden | 0.0 % | 0.0 - 0.1 % |
| playing, minimized | 0.1 % | 0.1 % |
| stopped, visible | 0.0 % | 0.0 % |
| stopped, hidden | 0.0 % | 0.0 % |

Percent of one CPU core. GPU load was not measured for the example.

## Deliberate defects

| Defect | Result |
| --- | --- |
| the application forgets that it hid its window | caught |
| a hidden canvas is drawn | caught |
| two frames per change | caught |
| a stopped canvas never rests | caught |
| the background work wakes a hidden window | caught |
| the settings stay when the main window is hidden | caught |
| the text cache has no limit | caught, after a test was added |
| a new text texture for every window width | caught, after a test was corrected |
| mood names do not shrink in a small window | not caught: the gaps shrink as well, and the row still fits |
| every control always looks as if the pointer were over it | not caught: only visible in a picture |

## Repeat it

```sh
export CARGO_TARGET_DIR=/tmp/drift-target   # outside the package
(cd example && cargo test && cargo build --release)
tools/private-display.sh start
tools/private-display.sh run /tmp/drift-target/release/drift --play
sleep 3
tools/private-display.sh shot /tmp/drift.png
tools/measure.py "$(tools/private-display.sh pid)" --label playing
tools/private-display.sh stop
```
