---
name: expressive-native-ui-design
description: Design and build a visually expressive, responsive main window for a native desktop application, with a living interactive scene, glowing controls and type, smooth state transitions and no drawing cost while hidden. Use when a native interface looks like a generic utility, when designing a custom canvas in Rust with egui and eframe, or when such a canvas draws too often. Not for web pages or ordinary forms.
---

# Expressive native UI design

1. Read [AGENTS.md](AGENTS.md) and check [requirements.json](requirements.json) against your environment. In particular: can you start a native window
   out of the operator's sight, and can you look at pictures?
2. Settle the inputs in [inputs.schema.json](inputs.schema.json) with the operator. Assume no access to the real desktop, profile or devices, and
   no change of framework.
3. Follow the twelve steps in [SCROLL.md](SCROLL.md). Load a reference when a step needs it:

| When | Read |
| --- | --- |
| choosing a direction, sorting controls | [Design principles](references/DESIGN.md) |
| writing drawing, frame, window or test code | [Recipes for egui](references/EGUI_RECIPES.md), then the matching file of [the example](example/README.md) |
| launching, capturing, finding a defect | [Launch, look, correct](references/INSPECTION.md) |
| measuring, finishing, handing over | [Acceptance](references/ACCEPTANCE.md) |
| weighing a decision, wanting real numbers | [Case study](references/CASE_STUDY.md) |

Only a canvas that draws too often? Read "Frames" and "Visible, minimized, hidden" in the recipes, and measure before and after.

Finish only when the criteria in [SCROLL.md](SCROLL.md) are met or listed as open. Report what was tested, measured, seen and not checked. Leave the
visual verdict to a person.
