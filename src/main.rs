//! TODO: Meaningful docs.

#![allow(clippy::missing_errors_doc, reason = "WIP")]

use clap as _;
use core::{error, time::Duration};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    style::Print,
    terminal,
};
use rand as _;
use std::io::{self, Read as _};

/// Default input reading Timeout.
const INPUT_TIMEOUT: Duration = Duration::from_millis(100);

fn main() -> Result<(), Box<dyn error::Error>> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();

    let mut buf = String::new();
    {
        let mut input = io::stdin().lock();
        let _bytes_read = input.read_to_string(&mut buf)?;
    }

    for line in buf.lines() {
        execute!(stdout, Print(line), Print("\r\n"))?;
    }

    while is_quitting_char_read(INPUT_TIMEOUT).is_ok_and(|should_quit| !should_quit) {}

    terminal::disable_raw_mode()?;
    Ok(())
}

/// Waits the given duration for a keypress and returns a bool
/// whether the Key quits the program.
fn is_quitting_char_read(dur: Duration) -> io::Result<bool> {
    if !event::poll(dur)? {
        return Ok(false);
    }
    Ok(matches!(
        event::read()?,
        Event::Key(
            KeyEvent {
                code: KeyCode::Char('q'),
                kind: KeyEventKind::Press,
                modifiers: KeyModifiers::NONE,
                ..
            } | KeyEvent {
                code: KeyCode::Char('c'),
                kind: KeyEventKind::Press,
                modifiers: KeyModifiers::CONTROL,
                ..
            },
        )
    ))
}

#[cfg(test)]
mod tests {
    #![expect(
        clippy::missing_panics_doc,
        reason = "https://github.com/rust-lang/rust-clippy/issues/12265"
    )]

    use insta as _;

    // TODO: Add meaningful tests
    #[test]
    fn it_works() {
        let result = 2_u8.checked_sub(3);
        assert!(result.is_none());
    }
}
