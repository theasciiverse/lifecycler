# Lifecycler (Asciiverse packaging)

cxreiff's terminal aquarium (Rust, Bevy 0.16; MIT, Apache-2.0 or CC0-1.0),
packaged for the Asciiverse catalog (id `lifecycler`, kind `art`). Not our code:
keep our changes small and separate, and list every one in PATCHES.md. The tank,
its creatures and how they live stay as upstream made them.

- `upstream` is github.com/cxreiff/lifecycler (branch `main`); ours is branch
  `asciiverse`, `origin` github.com/theasciiverse/lifecycler. Ours starts with an
  import of one commit, not with upstream's history, and the sound files carry no
  tags. Keep it so: never merge or push upstream's commits or tags, bring changes
  over as patches, and clean new sound files with
  `ffmpeg -i in.ogg -map_metadata -1 -map_metadata:s -1 -fflags +bitexact -c copy out.ogg`.
- `crates/bevy_ratatui_camera` is the published crate with another Cargo.toml.
- Build while working: `cargo build --profile quick`; the release profile takes
  ten minutes. On rover under the lock and memory cap.
- Test: `cargo test --profile quick`, then `python3 asciiverse/play-check.py
  target/quick/lifecycler --need-picture` (half a minute, pyte and ptyprocess),
  with and without `LIFECYCLER_RENDERER=software`. Scripts set
  `LIFECYCLER_NO_SOUND=1`; play-check does so itself.
- Look at the load after changes to drawing: about a third of one core with a
  card, half of one with Mesa's software renderer, at 100x30.
- Release: tag `v<upstream's version>-av.<n>`, push it, then run
  `asciiverse-smoke.yml` with `-f tag=...`. CI has no graphics card: Linux uses
  Mesa's software renderer, macOS and Windows check whatever they have.
- Preview: `asciiverse/record-preview.sh target/release/lifecycler` (five
  minutes: the fish have to grow first).
- Catalog drafts: `asciiverse/lifecycler.toml` and `.md`, copied to hub.
