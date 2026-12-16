# Launch, look, correct

## The private environment

Never use the operator's desktop, profile or devices for experiments. On Linux [private-display.sh](../tools/private-display.sh) starts an
invisible X11 display with a window manager and an empty home directory:

```sh
tools/private-display.sh start 1600x1200
tools/private-display.sh run path/to/application --its-options
tools/private-display.sh shot whole.png
tools/private-display.sh stop
```

- Feed the scene with data that moves and has strong colors, such as a test pattern. A gray screen shows no defects.
- Give the application a development remote, such as [remote.rs](../example/src/remote.rs): commands on standard input for state, size and
  `shot FILE.png`. It works the same on every system and needs no pointer. It does not replace step 10 of the method.
- High density: set the scale by environment variable, for winit on X11 `WINIT_X11_SCALE_FACTOR=2`.
- Real graphics driver without a visible window: a headless compositor with a GPU renderer and an X server inside. The case
  study used `weston --backend=headless --renderer=gl` with a rootful `Xwayland` and a window manager.
- Remember the process numbers you started and end only those. Matching command lines by pattern also finds your own shell.

## A round

1. Same state, same size, same data as before.
2. Whole window first: hierarchy, balance, what the eye meets first.
3. Then details, enlarged three to four times *without* smoothing: lit and unlit objects, text with bloom, icons, line ends,
   corners, the edge of every glow.
4. Name the defect, find its cause in the table, change that one thing.
5. Capture again and compare side by side. Run the tests before the next round.

Cover these states at least once: active, at rest, each mode, hover, keyboard focus, selected, empty, error, smallest size, 200 %.

## Defect catalogue

Seen in pictures or in use of the two programs, and corrected as described:

| What you see | Cause | Correction |
| --- | --- | --- |
| colored fog, objects drown in it | surface light too pale, too strong, reach too long | saturate the light, reduce reach and strength |
| dark ring around a bright object | its unlit body is still painted opaque | fade the body out as its own light grows |
| thin lines turn dark on a lit surface | painted with a covering color | draw them as light too |
| things look lit that are off | dark colors were brought to full brightness for the glow | a threshold: below it no glow at all |
| a star shines through an icon | the glow of each stroke adds up | one disc of light behind the icon |
| bands along a multicolored bar | a linear glow changes its color too fast | a few overlapping round glows |
| rings show corners at 200 % | 28 segments | 48 |
| captions hard to read on lit areas | captions keep their unlit color | brighter captions while the surface is lit |
| a caption crosses the border of the scene | fixed offset | place it on the other side near the border |
| the zoomed scene runs under the controls | no separation | darken the margins as far as the scene reaches into them |
| explanations in forms hard to read | stock size (9 points in egui) | 11.5 points |
| a switch shows "on" although the engine is stopped | one symbol bound to two states | one symbol per fact |
| the second window opens in a corner | no position given | the middle of the main window |
| the window draws twice as often as data arrives | `request_repaint()` per change | one frame per change, see the recipes |

Avoided by construction, so not seen here. Check for them if you build the primitives differently:

| What you would see | Cause |
| --- | --- |
| bright knots in the bends of a line | separate glowing segments overlap |
| a faint square around a glow | the falloff does not reach zero |
| flat white where lights overlap | the sum is clipped instead of compressed |
| a blurred or displaced bloom on another monitor | it was rendered for another pixel density |
| decoration jumps after a pause | it follows the global time |
| a flash in another color at the start | default clear color |

## Traps of the tools

- Synthetic clicks: winit on X11 ignores a pointer that returns to exactly the same pixel. Vary the position by one pixel
  before you report that a button works only once.
- `xwd` pictures may have 24 or 32 bits per pixel at depth 24. Read `bits_per_pixel`; a picture that seems too narrow has this
  cause.
- A request for a screenshot that is never answered is not a crash. Check that the window type supports it.
- Wait for transitions before capturing: one second after a switch.
