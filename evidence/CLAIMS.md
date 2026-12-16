# Evidence for the claims of this package

Levels as in the EngiScroll guide. "Case" is ScreenGlow at revision `104eb39` with its `UI_POLISH_REPORT.md`, "example" is
[EXAMPLE.md](EXAMPLE.md).

| Claim | Level | Where |
| --- | --- | --- |
| Additive triangles and one small texture are enough for glow, lines, text and lit surfaces | real environment | case, example |
| A window hidden by the application still gets drawing passes until the application checks its own flag | automated test, real environment | case, example |
| `request_repaint()` costs two frames, a delay above zero one | inspection of the source, automated test, measurement | egui 0.38.1 `context.rs`; example |
| Hidden and minimized windows cost as much as before the redesign | measurement | case |
| A resting canvas costs nothing | measurement | example |
| The design is expensive without a graphics driver | measurement | case, example |
| A complete interface can be tested without a window | automated test | case, example |
| The last round of inspection found a defect that all tests had passed | inspection of the session record | case |
| Immediate windows do not answer screenshot requests with the glow renderer | inspection of the source, real environment | eframe 0.38.1; example |
| winit 0.30 cannot hide windows on Wayland, and does not report covered windows on Windows and Wayland | inspection of the source | winit 0.30.13 |
| A covered window keeps drawing on compositing X11 desktops | inspection: statement in the report of the case | not repeated here |
| The same build draws correctly on Windows | Proton only | case; native Windows not judged |
| The interface appears on macOS | one picture from a virtual Mac | case, later revision; the example was only compiled for it |
| The appearance of the case is accepted | statement of the owner, 2026-12-16 | case |
| The appearance of the example is good | **open**: no person has judged it | |
| The method works for other agents and other projects | **unverified** | see below |
| The principles carry over to other toolkits | **unverified** expectation | |

## Not checked at all

Touch input, screen readers (names and roles are set, but nobody listened), several monitors with different density at the same time, HDR,
battery use, systems older than the tested one, the tray notes on other desktops than the case covers, and the macOS activity
against slowed timers.

## Independent reproduction

Wanted: another agent, another project, only this package. Record the agent, the start and the end revision, the number of rounds,
the filled tables of [Acceptance](../references/ACCEPTANCE.md), every place where the instructions were not sufficient, and the verdict of a
person. A useful baseline is the same task given to the same agent without this package.
