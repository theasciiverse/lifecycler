# Lifecycler

> **This is the Asciiverse edition** of [lifecycler](https://github.com/cxreiff/lifecycler) by cxreiff, made for Bevy Game Jam #5. It draws twice as finely, asks much less of the computer, runs without a graphics card where Mesa's software renderer is installed, and builds for Linux, macOS and Windows on Intel and ARM. [PATCHES.md](PATCHES.md) lists every change.

An aquarium that runs in your terminal: a decoration and fidget toy that lets you watch the life of your fish while you work. They hatch in the gravel, grow when you feed them, grow old, and make room for the next.

## Install

```sh
av install lifecycler
```

([asciiverse.sh](https://asciiverse.sh)), or take an archive from the [releases](https://github.com/theasciiverse/lifecycler/releases). To build it yourself: `cargo build --release`.

## Controls

|                       |                                   |
|-----------------------|-----------------------------------|
| Left click or drag    | drop food                         |
| `f`                   | drop food without a mouse         |
| Space                 | day or night                      |
| `m`                   | mute or unmute the sound effects  |
| `h`                   | show the keys                     |
| `d`                   | pictures per second               |
| `q`, Esc or Ctrl+C    | quit                              |

`lifecycler --mute` starts without sound. The more cells the window has, the sharper the picture: make the font smaller for more detail.

## What it needs

- A terminal with 24-bit or 256 colors that shows block characters. Mouse support is welcome but not needed.
- A graphics card with a Vulkan (Linux, Windows), Metal (macOS) or DirectX 12 (Windows) driver, or a software renderer: Mesa's on Linux (package `mesa-vulkan-drivers`, on Arch `vulkan-swrast`), on Intel and AMD machines the one that is part of Windows. No display is needed, so it also runs over SSH. With nothing to draw with it says so and leaves.
- Linux builds need glibc 2.35 or newer. Sound goes through ALSA where it is installed.

It saves nothing and does not use the network.

`LIFECYCLER_RENDERER=software` leaves the graphics card alone, `LIFECYCLER_NO_SOUND=1` the sound device. `LOG_LEVEL=debug lifecycler 2>lifecycler.log` writes a session log.

## License

MIT, Apache-2.0 or CC0-1.0, at your choice, as upstream has it.
