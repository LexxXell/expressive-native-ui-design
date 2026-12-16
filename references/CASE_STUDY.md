# Case study: the ScreenGlow canvas

[ScreenGlow](https://github.com/Patternity/ScreenGlow) lets lamps in a room follow the colors of the screen. It is a Rust program with egui,
eframe and the glow renderer for Linux and Windows. Its redesign in December 2026 is the main source of this package. It is an
example, not a template: nothing here requires a room, a dark theme or neon.

## Starting point and goal

Before: a plan of the room in the middle, a toolbar with mode buttons and drop-down lists above, a side panel with tabs, a status
bar. The owner's sentence for the redesign: *"ScreenGlow is a visual experience, not a configuration utility."* They accepted higher cost while the window is visible, and none while it is not.

## Decisions that held

| Decision | Reason |
| --- | --- |
| The room stays the main picture and is lit by the colors its lamps show now | the product explains itself without a caption |
| Six modes as luminous letters, only the current one in its color | one mood at a time; an underline marks it without color |
| One large power symbol for the engine, device states at the devices | "the engine runs" and "the lamp is on" are independent facts; one symbol cannot show both |
| Four things on the canvas: modes, power and brightness, view, one line of status | everything used in an ordinary session |
| All else in a native window with 13 pages in 3 groups | plain forms are easier to read and to test |
| "Add a light" on the canvas only in an empty room, "Edit" only with a selection | context instead of permanent buttons |
| Existing renderer, additive triangles | no shaders, no new dependency; the Windows build drew the same picture under Proton |
| A table with the old and the new place of every control | shows the owner that nothing was lost |

## Rejected or corrected

- **Glow along each stroke of the gear icon:** eight teeth added up to a star. Replaced by one disc of light.
- **A linear glow along a multicolored light bar:** every change of color showed as a band. Replaced by eight overlapping round glows.
- **An opaque housing for lamps:** a dark outline around bright lamps. It now fades with the brightness of the lamp.
- **Full brightness for every color in the bloom:** lamps without light looked lit. Found only in the very last look at final
  pictures, after all tests had passed. There is a threshold now, and a test for it.
- **One state for "engine runs" and "colors are shown":** a calibration image made the power symbol claim that the engine
  was on. Split into two values.
- **Identities derived from the surrounding layout:** replaced by fixed names, which also made the tests simple.
- **33 ms pause for decoration with live colors every 33 ms:** changed to 40 ms, so that the two do not alternate. The
  frame rate was about 35 per second with both. The step is reasoned, not proven by a measurement.
- **Shader effects, a web view, another toolkit:** not tried. Nothing in the goal needed them.

## Process

About twenty rounds of build, launch, picture, enlargement and correction, on an invisible display, partly with a test
pattern as the image source. Afterwards 15 deliberate defects: 13 were caught at once, one hit a redundant check that was
removed, one survived and led to another test. A suspected defect, "the gear opens the settings only once", was the test tool:
the synthetic pointer had returned to the same pixel.

## Measurements

One computer (GeForce RTX 3070 Ti, Linux, X11 server without a screen), release builds, window 1320 x 820, four emulated lamps, a moving test
image, 16 s per state, two rounds. CPU is percent of one core. Old is the version before the redesign. **These are
observations, not guarantees.**

| State | CPU old | CPU new | Frames/s old, new |
| --- | --- | --- | --- |
| visible, lighting on | 2.7 - 2.9 % | 6.6 - 6.8 % | 22, 35 |
| visible, lighting off | 0.1 % | 3.2 % | 0.5, 25 |
| minimized, lighting on | 0.6 % | 0.6 % | not drawn |
| in the tray, lighting on | 1.1 - 1.2 % | 1.0 - 1.1 % | 7, 7 passes without shapes |
| in the tray, lighting off | 0.0 % | 0.0 % | not drawn |
| software rendering, visible, lighting on | 63 % | 206 % | 22, 35 |
| software rendering, visible, lighting off | 1 % | 111 % | 0.5, 25 |

Memory grew from 85 to 87 MiB. GPU load read 0 to 8 % at the idle clock of the card, which says only that it is small.

What the table teaches:

- The requirement "nothing while hidden" was met because visibility was tested, not because the effects were cheap.
- The price of permanent decoration is the second row. ScreenGlow keeps it by choice. The [example](../example/README.md) lets a
  stopped canvas rest instead and pays nothing.
- Without a graphics driver the same scene needs two cores. This is a limit of large blended areas, and the open end of this
  design.

## Open ends

- On systems that do not report covered windows the canvas keeps drawing at 25 frames per second while covered.
- The settings window is drawn together with the canvas, so both cost while both are visible.
- The appearance on native Windows, and everything with real lamps, was not part of this milestone.
- macOS came later: the window was seen on a virtual Mac; behavior in the menu bar over time was not.

The owner has accepted the appearance, as reported on 2026-12-16. The last revision of the interface before that was
[`104eb39`](https://github.com/Patternity/ScreenGlow/tree/104eb3944c35a12f192e03be4c08ae62622e2444); its report is `UI_POLISH_REPORT.md` in the same repository.
