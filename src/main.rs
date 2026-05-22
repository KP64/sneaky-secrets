//! CLI tool that tries to emulate the data decryption effect in the 1992 movie Sneakers.

// TODO: Performance optimization (for CPU)

#![expect(
    clippy::missing_errors_doc,
    reason = "Errors would be mainly due to external factors"
)]
#![expect(clippy::std_instead_of_alloc, reason = "Arc False Positive")]

use core::{
    error, mem,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use crossterm::{
    cursor::{MoveToColumn, MoveToPreviousLine},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal,
};
use rand::{
    RngExt as _,
    rngs::ThreadRng,
    seq::{IndexedRandom as _, IteratorRandom as _},
};
use std::{
    io::{self, IsTerminal as _, Read as _},
    sync::Arc,
    thread,
};

/// The first n decryption iterations to not actually decrypt anything.
const DECRYPTION_SKIPPING_ITERATIONS: usize = 1000;

/// The probability with which the chosen Cell is decrypted.
const DECRYPTION_PROBABILITY: f64 = 0.3;

/// The delay between printing each character in the on the fist encryption render.
const FIRST_RENDER_DELAY: Duration = Duration::from_millis(5);

/// Code page 437 (CCSID 437) <https://en.wikipedia.org/wiki/Code_page_437>.
const ENCRYPTION_CHARACTERS: &[char] = &[
    // 0x0
    '\u{0000}', '\u{263a}', '\u{263b}', '\u{2665}', '\u{2666}', '\u{2663}', '\u{2660}', '\u{2022}',
    '\u{25d8}', '\u{25cb}', '\u{25d9}', '\u{2642}', '\u{2640}', '\u{266a}', '\u{266b}', '\u{263c}',
    // 1x16
    '\u{25ba}', '\u{25c4}', '\u{2195}', '\u{203c}', '\u{00b6}', '\u{00a7}', '\u{25ac}', '\u{21a8}',
    '\u{2191}', '\u{2193}', '\u{2192}', '\u{2190}', '\u{221f}', '\u{2194}', '\u{25b2}', '\u{25bc}',
    // 2x32
    ' ', '!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/',
    // 3x48
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':', ';', '<', '=', '>', '?',
    // 4x64
    '@', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O',
    // 5x80
    'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '[', '\\', ']', '^', '_',
    // 6x96
    '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
    // 7x112
    'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '{', '|', '}', '~', '\u{2302}',
    // 8x128
    '\u{00c7}', '\u{00fc}', '\u{00e9}', '\u{00e2}', '\u{00e4}', '\u{00e0}', '\u{00e5}', '\u{00e7}',
    '\u{00ea}', '\u{00eb}', '\u{00e8}', '\u{00ef}', '\u{00ee}', '\u{00ec}', '\u{00c4}', '\u{00c5}',
    // 9x144
    '\u{00c9}', '\u{00e6}', '\u{00c6}', '\u{00f4}', '\u{00f6}', '\u{00f2}', '\u{00fb}', '\u{00f9}',
    '\u{00ff}', '\u{00d6}', '\u{00dc}', '\u{00a2}', '\u{00a3}', '\u{00a5}', '\u{00a7}', '\u{0192}',
    // Ax160
    '\u{00e1}', '\u{00ed}', '\u{00f3}', '\u{00fa}', '\u{00f1}', '\u{00d1}', '\u{00aa}', '\u{00ba}',
    '\u{00bf}', '\u{2310}', '\u{00ac}', '\u{00bd}', '\u{00bc}', '\u{00a1}', '\u{00ab}', '\u{00bb}',
    // Bx176
    '\u{2519}', '\u{2592}', '\u{2593}', '\u{2502}', '\u{2524}', '\u{2561}', '\u{2562}', '\u{2556}',
    '\u{2555}', '\u{2563}', '\u{2551}', '\u{2557}', '\u{255d}', '\u{255c}', '\u{255b}', '\u{2510}',
    // Cx192
    '\u{2514}', '\u{2534}', '\u{252c}', '\u{251c}', '\u{2500}', '\u{253c}', '\u{255e}', '\u{255f}',
    '\u{255a}', '\u{2554}', '\u{2569}', '\u{2566}', '\u{2560}', '\u{2550}', '\u{256c}', '\u{2567}',
    // Dx208
    '\u{2568}', '\u{2564}', '\u{2565}', '\u{2559}', '\u{2558}', '\u{2552}', '\u{2553}', '\u{256b}',
    '\u{256a}', '\u{2518}', '\u{250c}', '\u{2588}', '\u{2584}', '\u{258c}', '\u{2590}', '\u{2580}',
    // Ex224
    '\u{03b1}', '\u{00df}', '\u{0393}', '\u{03c0}', '\u{03a3}', '\u{03c3}', '\u{00b5}', '\u{03c4}',
    '\u{03a6}', '\u{0397}', '\u{03a9}', '\u{03b4}', '\u{221e}', '\u{03c6}', '\u{03b5}', '\u{2229}',
    // Fx240
    '\u{2261}', '\u{00b1}', '\u{2265}', '\u{2264}', '\u{2320}', '\u{2321}', '\u{00f7}', '\u{2248}',
    '\u{00b0}', '\u{2219}', '\u{00b7}', '\u{221a}', '\u{207f}', '\u{00b2}', '\u{25a0}', '\u{00a0}',
];

/// Default input reading Timeout.
const INPUT_TIMEOUT: Duration = Duration::from_millis(100);

/// The State of a character.
struct Cell {
    /// The character to be represented.
    content: char,

    /// Encryption state of the character.
    encrypted: bool,
}

impl Cell {
    /// First encryption of the Cell.
    fn encrypt(&mut self, rand: &mut ThreadRng) {
        if !matches!(self.content, '\n' | ' ')
            && let Some(enc) = ENCRYPTION_CHARACTERS.choose(rand)
        {
            self.content = *enc;
            self.encrypted = true;
        }
    }

    /// Prints the Cell correctly depending on its state.
    fn print<W>(&self, writer: &mut W) -> io::Result<()>
    where
        W: io::Write,
    {
        let color = if self.encrypted {
            Color::White
        } else {
            Color::Rgb {
                r: 59,
                g: 153,
                b: 255,
            }
        };

        if self.content == '\n' {
            crossterm::execute!(writer, Print(self.content), MoveToColumn(0))
        } else {
            crossterm::execute!(
                writer,
                SetForegroundColor(color),
                Print(self.content),
                ResetColor
            )
        }
    }

    /// Updates the Cell's content if it is encrypted.
    fn update(&mut self, rand: &mut ThreadRng) {
        if self.encrypted
            && let Some(enc) = ENCRYPTION_CHARACTERS.choose(rand)
        {
            self.content = *enc;
        }
    }
}

fn main() -> Result<(), Box<dyn error::Error>> {
    // If nothing to be encrypted just return immediately
    if io::stdin().lock().is_terminal() {
        return Ok(());
    }

    // TODO: Make sure the memory orderings are correct
    let is_running = Arc::new(AtomicBool::new(true));

    let event_handle = {
        let cis_running = Arc::clone(&is_running);
        thread::spawn(move || {
            while cis_running.load(Ordering::Acquire)
                && is_quitting_char_read(INPUT_TIMEOUT).is_ok_and(|should_quit| !should_quit)
            {
            }
            cis_running.store(false, Ordering::Release);
        })
    };

    terminal::enable_raw_mode()?;
    let mut writer = io::stdout();

    let mut buf = String::new();
    // FIX: Tries to read until newline. We don't want that.
    let _bytes_read = io::stdin().lock().read_to_string(&mut buf)?;

    let mut rng = rand::rng();

    let original_text = buf.chars().filter(|ch| *ch != '\r').map(|ch| Cell {
        content: ch,
        encrypted: false,
    });

    let encrypted_text = original_text
        .clone()
        .map(|mut cell| {
            cell.encrypt(&mut rng);
            cell
        })
        .collect::<Vec<_>>();

    render_slowly(&mut writer, &encrypted_text, &is_running)?;

    // TODO: Take in a keypress here in order to proceed with decryption
    decryption(
        &mut writer,
        original_text.collect(),
        encrypted_text,
        &is_running,
        &mut rng,
    )?;

    is_running.store(false, Ordering::Release);
    event_handle
        .join()
        .map_err(|_err| "Couldn't join the event listening thread")?;

    terminal::disable_raw_mode()?;
    Ok(())
}

/// The decryption process.
fn decryption<W>(
    writer: &mut W,
    mut original_text: Vec<Cell>,
    mut encrypted_text: Vec<Cell>,
    is_running: &Arc<AtomicBool>,
    rng: &mut ThreadRng,
) -> io::Result<()>
where
    W: io::Write,
{
    let newline_count = original_text.iter().filter(|x| x.content == '\n').count();

    let mut iterations_to_skip_decryption = DECRYPTION_SKIPPING_ITERATIONS;

    while is_running.load(Ordering::Acquire) {
        for cell in &mut encrypted_text {
            cell.update(rng);
        }
        crossterm::execute!(
            writer,
            MoveToPreviousLine(newline_count.try_into().unwrap_or(u16::MAX))
        )?;
        for cell in &encrypted_text {
            cell.print(writer)?;
        }

        let encrypted_indices = encrypted_text
            .iter()
            .enumerate()
            .filter_map(|(idx, cell)| cell.encrypted.then_some(idx));
        let Some(idx) = encrypted_indices.choose(rng) else {
            // Nothing to decrypt anymore.
            break;
        };

        if let Some(new_val) = iterations_to_skip_decryption.checked_sub(1) {
            iterations_to_skip_decryption = new_val;
            continue;
        }
        if rng.random_bool(DECRYPTION_PROBABILITY)
            && let Some(encrypted) = encrypted_text.get_mut(idx)
            && let Some(original) = original_text.get_mut(idx)
        {
            mem::swap(encrypted, original);
        }
    }
    Ok(())
}

/// The first encrypted render.
fn render_slowly<W>(writer: &mut W, text: &[Cell], is_running: &Arc<AtomicBool>) -> io::Result<()>
where
    W: io::Write,
{
    for cell in text {
        if !is_running.load(Ordering::Acquire) {
            break;
        }
        cell.print(writer)?;
        thread::sleep(FIRST_RENDER_DELAY);
    }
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
