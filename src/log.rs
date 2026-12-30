//! Session log, off unless asked for: `LOG_LEVEL=debug lifecycler 2>life.log`
//! writes every key and click, what happens in the tank and a line a second on
//! its state to the standard error output, when that is not the terminal.

use std::io::{self, IsTerminal, Write};
use std::sync::OnceLock;
use std::time::Instant;

fn started() -> Option<&'static Instant> {
    static LOG: OnceLock<Option<Instant>> = OnceLock::new();
    LOG.get_or_init(|| {
        let asked = ["LOG_LEVEL", "RUST_LOG"].iter().any(|name| {
            std::env::var(name)
                .is_ok_and(|level| ["debug", "trace"].contains(&&*level.to_ascii_lowercase()))
        });
        (asked && !io::stderr().is_terminal()).then(Instant::now)
    })
    .as_ref()
}

pub fn enabled() -> bool {
    started().is_some()
}

/// Writes one line when a log was asked for.
pub fn log(message: impl std::fmt::Display) {
    if let Some(started) = started() {
        let line = format!("{:.3} {message}\n", started.elapsed().as_secs_f64());
        let _ = io::stderr().write_all(line.as_bytes());
    }
}
