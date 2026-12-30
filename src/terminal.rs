//! Starting, running and leaving in an orderly way: the loop, signals, and the
//! one line that says why when something goes wrong.

use std::io::{self, IsTerminal, Write};
use std::panic::PanicHookInfo;
use std::process::exit;
use std::time::{Duration, Instant};

use bevy::{app::PluginsState, prelude::*, tasks::tick_global_task_pools_on_main_thread};
use bevy_ratatui::{kitty::KittyEnabled, mouse::MouseEnabled, RatatuiContext};
use crossterm::{
    cursor, event,
    event::{DisableMouseCapture, Event, KeyEventKind, PopKeyboardEnhancementFlags},
    execute, terminal,
};

use crate::log::log;

/// Pictures per second with a graphics card, and with a software renderer.
const CARD_FPS: f64 = 24.;
const SOFTWARE_FPS: f64 = 15.;

/// Whether there is a terminal to draw in and to read keys from.
pub fn is_there() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

/// Shows why there is no aquarium until a key is pressed, then leaves with the
/// same line on the standard error output.
pub fn explain_and_leave(why: &str) -> ! {
    log(why);
    let _ = wait_with(why);
    eprintln!("{why}");
    exit(1)
}

fn wait_with(why: &str) -> io::Result<()> {
    let mut out = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(out, terminal::EnterAlternateScreen)?;
    // lines broken between words
    let width = terminal::size()?.0.max(20) as usize - 1;
    let mut line = String::new();
    for word in why.split(' ').chain(["\n", "Press", "any", "key."]) {
        if word == "\n" || line.len() + word.len() + 1 > width {
            write!(out, "{line}\r\n")?;
            line.clear();
        }
        if word != "\n" {
            line += word;
            line.push(' ');
        }
    }
    write!(out, "{line}")?;
    out.flush()?;
    let stop = stop_signals();
    while !stop() {
        if event::poll(Duration::from_millis(100))?
            && matches!(event::read()?, Event::Key(key) if key.kind == KeyEventKind::Press)
        {
            break;
        }
    }
    execute!(out, terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()
}

/// Undoes what was changed in the terminal, from any thread.
fn give_back() {
    let _ = execute!(
        io::stdout(),
        PopKeyboardEnhancementFlags,
        DisableMouseCapture,
        terminal::LeaveAlternateScreen,
        cursor::Show
    );
    let _ = terminal::disable_raw_mode();
}

/// Any panic, on whatever thread, gives the terminal back and ends the program
/// with one line. The session log has the details.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info: &PanicHookInfo| {
        log(info);
        give_back();
        let text = info
            .payload()
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| info.payload().downcast_ref::<&str>().copied())
            .unwrap_or("unknown error");
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let _ = writeln!(io::stderr(), "Lifecycler had to stop: {text}");
        exit(1)
    }));
}

/// True once the system has asked the program to end. When the terminal is
/// gone, crossterm reads it for ever and the loop never comes round to look, so
/// a thread ends the program if the loop hasn't done it after a while.
#[cfg(unix)]
fn stop_signals() -> impl Fn() -> bool {
    use signal_hook::{
        consts::{SIGHUP, SIGINT, SIGTERM},
        iterator::Signals,
    };
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    };
    let stop = Arc::new(AtomicBool::new(false));
    if let Ok(mut signals) = Signals::new([SIGHUP, SIGINT, SIGTERM]) {
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            if signals.forever().next().is_some() {
                stop.store(true, Ordering::Relaxed);
                std::thread::sleep(Duration::from_secs(3));
                log("asked to end by a signal, and the loop is stuck");
                give_back();
                exit(0)
            }
        });
    }
    move || stop.load(Ordering::Relaxed)
}

/// Windows ends the program itself when its console is closed.
#[cfg(not(unix))]
fn stop_signals() -> impl Fn() -> bool {
    || false
}

/// The main loop: a steady number of pictures a second. A software renderer
/// also gets pauses at least as long as its work, so that a slow machine shows
/// fewer pictures instead of being kept busy.
pub fn run(mut app: App, software: bool) -> AppExit {
    while app.plugins_state() == PluginsState::Adding {
        tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let stop = stop_signals();
    let period = Duration::from_secs_f64(1. / if software { SOFTWARE_FPS } else { CARD_FPS });
    let result = loop {
        let start = Instant::now();
        app.update();
        if let Some(result) = app.should_exit() {
            break result;
        }
        if stop() {
            log("asked to end by a signal");
            break AppExit::Success;
        }
        let work = start.elapsed();
        let pause = period.saturating_sub(work);
        std::thread::sleep(if software { pause.max(work) } else { pause });
    };
    // in this order, or the terminal keeps some of the modes
    let world = app.world_mut();
    world.remove_resource::<KittyEnabled>();
    world.remove_resource::<MouseEnabled>();
    world.remove_resource::<RatatuiContext>();
    log(format_args!("left: {result:?}"));
    result
}
