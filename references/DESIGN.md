# Design principles

Independent of any toolkit.

## One picture

A utility window shows the program's structure: groups, labels, sliders. An expressive window shows its *subject*. Look for
the picture the user already has in mind: the room, the route, the mix, the remaining time. Draw that, and put the controls
into it.

- The picture is made of real state, never of a looping decoration that ignores it.
- Direct manipulation comes first: moving a thing in the scene is the control and its own feedback.
- If the scene could be replaced by a stock photograph without loss, it is a background, not a scene.

## Hierarchy

| Level | What | How it looks |
| --- | --- | --- |
| 1 | the scene | the only large, bright, colored area |
| 2 | the current mode and the main switch | accent color, glow, one additional mark that is not color |
| 3 | other daily controls | unlit but readable; they light up for pointer and focus |
| 4 | status | small, quiet, at the edge; a person only looks there when something is wrong |
| 5 | everything technical | not here |

Brightness is the currency. If everything glows, nothing is emphasized. Show the accent color only where something is on.

## Aesthetic controls and technical configuration

Ask of each control: *does somebody use it in an ordinary session?* If yes, it belongs to the scene. If it is set once, belongs
to diagnosis, or needs an explanation, it belongs to a settings window with plain forms, readable text sizes and a list of
pages by topic. The settings share palette and headings with the canvas and nothing else; a form with glowing labels is
hard to read.

- Keep both paths for important values, for example brightness on the canvas and in the settings.
- Offer context instead of permanent buttons: "edit" appears when something is selected, "add the first one" when the scene
  is empty.
- Keep a table with the old and the new place of every control. It is the proof that a simpler window did not lose
  functions, and the answer to "where did it go?".

## Truthful light

Glow is read as "on". Therefore:

- A light must be dark when the thing it stands for is dark, disconnected or unknown, even if that costs beauty.
- Do not mix two states in one symbol. "The engine runs" and "the device is on" need two places.
- Every state also has a form: an underline, another symbol, a word. This helps people who cannot tell the colors apart,
  and everybody in sunlight.

## Color, type, form

- A ground close to black, slightly tinted, with very weak large clouds of light. Both programs do this; pure black was not tried.
- One accent at a time. Several modes may own a color each, if only the current one is shown.
- Light on a dark ground needs more saturation than the same color as paint; pale light looks like fog.
- Very bright light has a white core and a colored surrounding.
- One typeface for the canvas, in spaced capitals for a few short words. Full sentences stay in the interface font.
- Thin lines of 1 to 1.5 points for icons, all with the same thickness.

## Movement

| Movement | Duration | Purpose |
| --- | --- | --- |
| answer to pointer and focus | 0.15 to 0.2 s | "this reacts" |
| change of mode, gliding mark | 0.25 to 0.35 s | connects the old and the new place |
| main switch, the scene lights up | 0.6 to 0.8 s | weight |
| breathing, drifting | 5 s and more, a few percent | "this is alive" |

The state changes at the click, only the picture takes time; no input waits for a transition. Nothing flashes. Anything that
moves only for decoration can be switched off, and the interface must be complete without it.

## Restraint

Before you add an effect, name the state it shows. Good reasons to remove one: text becomes harder to read, two bright things
compete, or you cannot say what the user learns from it.

A framework migration, a web view or custom shaders are not part of a visual redesign. Consider them only after a measured
limit of what you have.
