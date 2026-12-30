use bevy::prelude::*;
use lifecycler::{renderer, terminal, AppPlugin};

const HELP: &str = "\
Lifecycler, an aquarium for your terminal, by cxreiff.

  lifecycler           watch the fish
  lifecycler --mute    start without sound effects
  lifecycler --help    this text
  lifecycler --version

Click, drag or f    drop food
Space               day or night
m                   sound effects on or off
h                   show the keys
d                   pictures per second
q, Esc or Ctrl+C    quit

LIFECYCLER_RENDERER=software  draw with the processor, not the graphics card
LIFECYCLER_NO_SOUND=1         never open the sound device
LOG_LEVEL=debug               session log on the standard error output:
                              LOG_LEVEL=debug lifecycler 2>lifecycler.log";

fn main() -> AppExit {
    let mut muted = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--mute" => muted = true,
            "-h" | "--help" => {
                println!("{HELP}");
                return AppExit::Success;
            }
            "-V" | "--version" => {
                println!("lifecycler {}", env!("CARGO_PKG_VERSION"));
                return AppExit::Success;
            }
            _ => {
                eprintln!("Lifecycler doesn't know {arg}; see lifecycler --help");
                return AppExit::from_code(2);
            }
        }
    }
    if !terminal::is_there() {
        eprintln!("Lifecycler draws in a terminal; start it in one.");
        return AppExit::from_code(1);
    }
    terminal::install_panic_hook();
    let Some(renderer) = renderer::find() else {
        terminal::explain_and_leave(renderer::NO_RENDERER)
    };
    let software = renderer.software;
    let mut app = App::new();
    app.add_plugins(AppPlugin::new(renderer, muted));
    terminal::run(app, software)
}
