# Changes from upstream

This is the Asciiverse packaging of [lifecycler](https://github.com/cxreiff/lifecycler)
by cxreiff, a terminal aquarium in Rust with Bevy (MIT, Apache-2.0 or CC0-1.0,
your choice). Upstream is the `upstream` remote; this build is its `main` at
c7b7242 (May 2025), version 0.2.9, imported as one commit, without the tags of
the sound files. The tank, its creatures and the rules of their lives are
upstream's, unchanged.

## Code

- **Finer picture** (`src/cells.rs`, new; `src/draw.rs`): quadrant blocks, two
  colors and four dots a cell, instead of half blocks. Only cells that change
  are sent. In 24-bit color or 256 colors, by what the terminal says it has;
  with 256 the colors are made stronger, or most fish would be gray.
- **Finding a renderer** (`src/renderer.rs`, new; `src/main.rs`): asks for
  Vulkan, Metal or DirectX 12 before anything starts, a card or a software
  renderer. With none, one plain line instead of a crash. OpenGL is left out:
  one of Bevy's shaders stops the program there.
- **Load** (`src/terminal.rs`, new; `src/camera.rs`, `src/lib.rs`): 24 pictures
  a second instead of 90, 15 with a software renderer, which also gets smaller
  shadows and pauses as long as its work. Drifts that were steps per picture
  are now steps in time, so they look the same (`src/general.rs`,
  `src/pellets.rs`, `src/creatures/`).
- **Leaving** (`src/terminal.rs`): SIGTERM, SIGHUP and SIGINT end it like `q`,
  and any fault gives the terminal back and prints one line. A thread sees
  to it when the terminal's window is closed: crossterm then reads the closed
  terminal for ever, and the aquarium stayed behind unseen at full speed.
- **Bubbles** (`src/bubbles.rs`): the same bubble every five seconds, drawn as a
  small square of its own. Upstream runs a particle system on the graphics card
  for it, from an unreleased library.
- **Sound** (`src/sound.rs`, `src/alsa_out.rs`, new): upstream's three sounds,
  through a small mixer that opens the device only when there is something to
  hear. On Linux the ALSA library is loaded then, not linked. Without it, or
  without a device, the aquarium is silent.
- **Keys** (`src/input.rs`, `src/draw.rs`): `f` drops food without a mouse, `h`
  shows a line of keys, which also stands there for the first seconds, Esc
  quits, capital letters work. "Filling the tank ..." until the first picture.
- **Windows on ARM** (`src/renderer.rs`): the system's software renderer is left
  alone there, because it crashes after a picture or two; without a graphics
  card the plain line comes instead.
- **Narrow windows** (`src/camera.rs`): the view opens up until the sides of the
  tank fit. A click works in any window size.
- **Session log** (`src/log.rs`, new; `src/creatures/lifecycle.rs`):
  `LOG_LEVEL=debug lifecycler 2>lifecycler.log`.
- **Options** (`src/main.rs`): `--mute`, `--help`, `--version`.

## Packaging

- `crates/bevy_ratatui_camera` is version 0.14.0 as published, without its
  examples; its `Cargo.toml` takes Bevy without the default features (windows,
  sound, gamepads). `Cargo.toml` asks only for the parts that are used.
- Upstream's workflows and `config.toml` are gone. `asciiverse-check.yml` runs
  formatter, clippy, tests and the aquarium on a software renderer,
  `asciiverse-release.yml` calls it and builds six archives,
  `asciiverse-smoke.yml` installs and tries them.
- `asciiverse/`: catalog drafts, preview, play-check, and the script that
  collects the licenses of the crates (`LICENSES-DEPENDENCIES.txt`).
