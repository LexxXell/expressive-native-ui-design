# Expressive Native UI Design

Turn the main window of a native desktop application from a collection of stock controls into one living picture that people
enjoy using, without losing a function, and without drawing a single frame while nobody can see it.

![A scene of lights is composed, launched, looked at and measured in a loop; a hidden window draws nothing](assets/cover.svg)

This scroll is for AI coding agents and the people who direct them. It contains a method in twelve steps, design principles that apply
to any toolkit, tested recipes for Rust with egui and eframe, a catalogue of visual defects with causes, acceptance criteria, and a
complete small application to read, run and take apart.

## Use with an agent

Open the [Expressive Native UI Design Scroll](https://patternity.github.io/engiscrolls/scroll/49353940/expressive-native-ui-design/) and select **Copy for
Agent**. Paste into your AI agent and describe your task. Tell it which application to work on, which files may change, and who decides
about the appearance. **Copy Link** shares the page, **Download Package** and **View Source** are for inspection and offline use.

With a local copy, point your agent at [SKILL.md](SKILL.md):

> Use this scroll to redesign the main window of the application in `PATH`. Its purpose is PURPOSE. Keep all functions and the
> settings format. Do not use my desktop or my profile. I decide about the appearance.

## What is inside

| File | Content |
| --- | --- |
| [SCROLL.md](SCROLL.md) | the method, its acceptance criteria and limits |
| [Design principles](references/DESIGN.md) | scene, hierarchy, truthful light, movement, restraint; no toolkit needed |
| [Recipes for egui](references/EGUI_RECIPES.md) | light without shaders, frames, visibility, tray, second window, tests without a window |
| [Launch, look, correct](references/INSPECTION.md) | invisible display, rounds of inspection, defect catalogue |
| [Acceptance](references/ACCEPTANCE.md) | functional, measured and human acceptance, kept apart |
| [Case study](references/CASE_STUDY.md) | the redesign of ScreenGlow: decisions, corrections, measurements |
| [Example](example/README.md) | Drift, a runnable scene of about 1600 lines with its tests |
| [Evidence](evidence/CLAIMS.md) | what was observed, at which level, and what was not |
| [Provenance](evidence/PROVENANCE.md) | where the code comes from, and its licenses |

## Requirements and limits

The principles need nothing. The recipes need Rust 1.95 or later with egui and eframe 0.38; the inspection tools need Linux with X11. An agent should be able
to start the application privately and to view pictures. See [requirements.json](requirements.json).

The method comes from two programs by the same author. Independent reproduction is still missing and planned after this first release,
appearance on native Windows was not judged, and the scene is expensive without a graphics driver. The details are in
[Evidence](evidence/CLAIMS.md).

## License and origin

Released by LexxXell under the [MIT license](LICENSE), including the example. Source and issues:
[LexxXell/expressive-native-ui-design](https://github.com/LexxXell/expressive-native-ui-design).

Some drawing code of the example was adapted from [ScreenGlow](https://github.com/Patternity/ScreenGlow), a separate program under GPL-3.0-only, and is
released here under MIT by its author. [Provenance](evidence/PROVENANCE.md) names the functions and explains the licenses of the dependencies.
