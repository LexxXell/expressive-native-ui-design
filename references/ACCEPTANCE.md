# Acceptance

Three separate results. Never let one stand in for another.

## A. Functional, by tests

| Check | Expected |
| --- | --- |
| each daily control, clicked through the complete interface | the setting changes, nothing else does |
| smallest supported size | every control inside the window, no overlap, still clickable |
| several sizes up to a large monitor | controls stay clear of the scene |
| keyboard alone | focus visible, sliders and moving objects react to arrow keys |
| hidden, minimized | zero shapes; no repaint requested; background work goes on |
| shown again | complete picture in the next pass, transitions continue |
| minimized with an open second window | the second window works, the canvas does not draw |
| at rest, after transitions | no repaint requested, or the accepted decoration only |
| one change of live data | one frame |
| every page of the settings opened | no setting changed by looking at it |
| profile written by the previous version | loads, and is stored unchanged if nothing was changed |

Then break the logic on purpose, one defect at a time: forget the own hidden flag, draw regardless of visibility, request
permanent frames, wake the hidden window. Each must make a test fail. A defect that changes only the appearance will not;
this is what the pictures are for.

## B. Performance, by measurement

Measure each cell separately, after transitions have ended:

| | active (live data, movement) | at rest |
| --- | --- | --- |
| **visible** | CPU, frames per second, GPU | CPU near zero, or the accepted price of decoration |
| **minimized** | as if there were no window | zero |
| **hidden in the tray** | as if there were no window | zero |

Repeat the visible row with software rendering. Record: computer, graphics driver, window size, scale, build type, data source, duration,
rounds, and the same table for the old build.

Method on Linux: [measure.py](../tools/measure.py) reads CPU time, context switches and memory of one process. Elsewhere use the system's
own tool and write down which. Frames come from a counter in the application; print it on request, because a periodic
print wakes the program you are measuring.

- At least two rounds of 12 seconds per state. Rounds that differ by more than the effect prove nothing.
- One measurement at a time. Two overlapping benchmark scripts in the case study produced negative loads.
- Look at the picture and the log while measuring: a first series there measured a program that had no image source.
- GPU load is only an order of magnitude when the card idles at its lowest clock.
- Count frames first. If they are right and the cost is still too high, look at covered area and blending, not at triangles.

Reasonable goals, to be confirmed by the operator and not promised by this package: hidden and minimized within measuring
noise of the old build; visible a few percent of one core with a graphics driver. **Software rendering is a different
world**: large blended areas cost a large part of a core or more. Decide whether that case matters. If it does, offer a calm
mode without decoration and with fewer frames.

Responsiveness: the state changes in the pass that receives the click, independent of all transitions. Nothing in the drawing
code waits for a device, a file or a network.

## C. Human, by a person

Prepare it, do not decide it. Hand over:

1. The running build and how to start it without touching the real profile.
2. Pictures: active, at rest, every mode, settings, selected, empty, error, smallest size, 200 %.
3. The table of moved controls, and the measurements next to those of the old build.
4. What was not tested, and the questions you could not answer.

Ask for a judgment in use, not only of pictures: find the main switch, change the mode, move something, find a rare option,
leave it open for ten minutes. Record who accepted which revision. Until then write "visual acceptance is open", also if you
are convinced of the result.
