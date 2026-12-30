# For upstream

What could go back to [cxreiff/lifecycler](https://github.com/cxreiff/lifecycler)
and [cxreiff/bevy_ratatui_camera](https://github.com/cxreiff/bevy_ratatui_camera).
Nothing has been sent; David decides.

1. `bevy_ratatui_camera` without Bevy's default features: windows, sound and
   gamepads are linked into every program that uses it.
2. OpenGL: `textureLoad` from depth textures stops the program when only an
   OpenGL driver is found; `Backends::PRIMARY` avoids it.
3. Quadrant blocks (`src/cells.rs`): twice the detail across, in the same
   two colors a cell.
4. Drifts that are steps per frame (pellets, idle fish and snails, starfish).
5. One plain line instead of a panic without a renderer.
6. ALSA loaded at run time.
