# Design an expressive native interface

## Objective

Give a native desktop application a main window with a visual identity of its own: one living, interactive scene
instead of rows of stock controls, with complete usability, and at almost no cost while nobody can see it.

The result is measurable except for one part. Function, reach, readability, repaint behavior and resource use are
checked with the criteria in [Acceptance](references/ACCEPTANCE.md). Whether it is beautiful is decided by a person.

## Prerequisites

- A native application that builds and starts, or permission to create one, and its purpose in one sentence.
- A way to run it and look at pictures of it. An agent that cannot view images can do steps 1 to 7, 10 and 11, and must
  hand over steps 8 and 9.
- A revision or build from before the change, for comparison.
- From the operator: paths that may change, whether the real desktop, profile and hardware may be used (assume not), who
  accepts the appearance, and which existing behavior must stay.

The principles apply to any retained or immediate mode toolkit. The recipes and the runnable example use Rust with egui and
eframe 0.38 and the glow (OpenGL) renderer. Read the recipes as a list of problems if you use something else.

## Authorized scope

Change only the interface code the operator named. Keep settings formats, engines and protocols as they are. Work with a
private profile and an invisible display. Do not migrate to another framework or renderer to get effects: additive
triangles and one small texture carry everything shown here.

## Methodology

Each step names what you should see and what to do if you do not.

1. **Understand the product.** Write down its purpose, the one thing a user looks at it for, and the state it is in most of
   the time. *Expect* one sentence that names a picture ("the room, lit by its own lamps"). If only a list of functions
   comes out, ask the operator.
2. **Inspect the existing interface.** List every control and status with its place, its setting and its shortcut. Find the
   frame loop: who requests repaints, how live data arrives, what happens while the window is minimized or hidden.
   *Expect* a table that later proves that nothing was lost.
3. **Choose a direction.** One metaphor, one dark or light ground, one accent at a time, one display typeface, one kind of
   movement. Sort every item of step 2: *daily* controls go into the scene, everything else into a settings window. See
   [Design principles](references/DESIGN.md). If more than about seven controls are daily, the sorting is not finished.
4. **Compose the scene.** Reserve a stage for the main picture and margins for the controls, as functions of the window size
   with a test for the smallest one. Let the picture *be* the state: what is louder, closer or active shines more.
5. **Build the primitives.** Soft disc, luminous line, glowing text, light on a surface, tone curve. Nothing else is needed
   at first. Test their arithmetic. See [Recipes](references/EGUI_RECIPES.md).
6. **Bind appearance to state.** State changes at once; its picture follows in 0.15 to 0.8 s. Give every state a form that
   does not depend on color. Make sure that "off", "unknown" and "failed" cannot look like "on".
7. **Launch the real application** in a private environment, with data that moves. *Expect* a window in the first second,
   without a flash in another color. A test without a window does not replace this step.
8. **Capture and inspect.** Take the whole window, then enlarge details three to four times without smoothing. Compare with
   the [defect catalogue](references/INSPECTION.md). Most defects are invisible in a reduced picture.
9. **Refine.** Change one cause at a time and capture the same state again. Stop when a round finds only matters of taste;
   leave these to the person who accepts. Remove an effect if you cannot say what it tells the user.
10. **Verify interaction.** Real pointer, keyboard alone, smallest size, large size, 200 % density, long and non-Latin
    names, empty state, error state. Open, close and reopen every second window.
11. **Measure** every state on its own: visible, minimized, hidden, each with the application active and at rest, with and
    without a graphics driver. Compare with the old build. *Expect* zero drawn frames when nobody can see the window.
12. **Prepare the human decision.** Hand over the running build, pictures of every state, the table of moved controls, the
    measurements and the open questions. Report functional results as results and leave the appearance undecided.

Steps 7 to 9 are a loop. Plan for many short rounds: the case study took about twenty, and its last one still found a real
defect.

## Verification

- Run the project's own formatter, linter and tests, plus tests that drive the complete interface without a window.
- Break the visibility and repaint logic on purpose and see a test fail for each break.
- Mark each statement in your report as tested, measured, seen in a picture, or not checked.

[Evidence](evidence/CLAIMS.md) lists what this package itself observed and at which level.

## Acceptance criteria

1. Every function of the old interface is still reachable, and the table shows where.
2. All daily controls work with pointer and keyboard, have accessible names, and neither overlap nor leave the window at
   the smallest supported size.
3. No frame is drawn while the window is hidden or minimized, and background work continues.
4. A change of live data costs one frame, and a resting interface requests none, or the operator accepted the cost of
   permanent movement as a number.
5. The resource table covers all states and names the computer, the window size and the renderer.
6. A person has accepted the appearance, or the report says that this is still open.

## Recovery

If the design does not come together after several rounds, remove effects until the scene reads well in flat colors, then add
light again. If the cost is too high, count frames before optimizing a frame: wrong scheduling costs more than any effect.
If a picture cannot be taken, say so and hand over a build instead of describing what it should look like.

## Known limitations

The techniques were used in two programs by the same author and agent, one of them the example in this package. Nobody else
has reproduced them yet. The measurements come from one computer. See the limits in
[Evidence](evidence/CLAIMS.md) and [the case study](references/CASE_STUDY.md).
