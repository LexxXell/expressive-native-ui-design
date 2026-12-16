# Provenance and licenses

Inspected on 2026-12-16 before the first release.

## Text

All documents were written for this package from the source, the history, the report and the development record of ScreenGlow, and from the work on the example.

## Code

| Part | Origin |
| --- | --- |
| `example/src/light.rs` | adapted from `neon.rs` and `atmosphere.rs` of ScreenGlow. Nearly unchanged: `glow`, `mix`, `falloff`, `white`, `new`, `disc`, `line`, `halo`, `blur`, `box_blur`. Reworked: `ellipse`, `text`, `letters`, `expose` |
| `example/src/app.rs` | `canvas_visible` is the function of ScreenGlow; `draw` and `set_hidden` follow its structure |
| `example/src/controls.rs`, `look.rs`, `scene.rs` | new subject and layout. `focus_frame`, `control`, the row of moods, the pulse, the background and the gear follow ScreenGlow |
| `example/src/tests.rs` | new tests; the helper that runs passes and clicks follows the one of ScreenGlow |
| `example/src/engine.rs`, `model.rs`, `remote.rs`, `main.rs`, `tools` | written for this package |
| `assets/cover.svg` | drawn for this package |

ScreenGlow is published under GPL-3.0-only. Every commit of its repository, including all files named above, was made by LexxXell, and these files carry no
notice of another holder. LexxXell releases the adapted parts here under MIT as their author. This changes nothing about ScreenGlow itself,
which stays under GPL-3.0-only. Code of ScreenGlow that is not in this package is **not** available under MIT.

## Dependencies

The package contains no third-party source, font, picture or binary. `example/Cargo.lock` names 258 packages from crates.io that Cargo downloads for a build. All
of them offer a permissive license (MIT, Apache-2.0, BSD, ISC, Zlib, 0BSD, Unlicense or Unicode-3.0), some as one of several choices, and are compatible with
MIT source.

Whoever distributes a *built* program has to add their notices. In particular egui compiles in fonts under OFL-1.1 and the Ubuntu font
license.
