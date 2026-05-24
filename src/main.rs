//! CLI tool that tries to emulate the data decryption effect in the 1992 movie Sneakers.

#![expect(
    clippy::missing_errors_doc,
    reason = "Errors would be mainly due to external factors"
)]
#![expect(clippy::std_instead_of_alloc, reason = "Arc False Positive")]

// TODO: Configurable Parameters

/// Definitions for each character.
mod cell;

use crate::cell::Cell;
use core::{
    error, mem,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use crossterm::{
    cursor::{Hide, MoveToPreviousLine, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    terminal,
};
use rand::{Rng, RngExt as _, seq::IteratorRandom as _};
use std::{
    io::{self, IsTerminal as _, Read as _},
    sync::Arc,
    thread::{self, JoinHandle},
};

/// The first n decryption iterations to not actually decrypt anything.
const DECRYPTION_SKIPPING_ITERATIONS: usize = 100;

/// The probability with which the chosen Cell is decrypted.
const DECRYPTION_PROBABILITY: f64 = 0.5;

/// The delay between printing each character in the on the fist encryption render.
const FIRST_RENDER_DELAY: Duration = Duration::from_millis(5);

/// The delay between each decryption cycle.
const RENDER_DELAY: Duration = Duration::from_millis(33);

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

/// Spawns a thread to handle exit calls.
fn spawn_event_handler(token: &Arc<AtomicBool>) -> JoinHandle<()> {
    let is_running = Arc::clone(token);
    thread::spawn(move || {
        while is_running.load(Ordering::Acquire)
            && is_quitting_char_read(INPUT_TIMEOUT).is_ok_and(|should_quit| !should_quit)
        {}
        is_running.store(false, Ordering::Release);
    })
}

/// Encrypts every passed in [Cell].
fn encrypt_text<I, R>(text: I, rng: &mut R) -> Vec<Cell>
where
    I: Iterator<Item = Cell>,
    R: Rng,
{
    text.map(|mut cell| {
        cell.encrypt(rng);
        cell
    })
    .collect()
}

/// Reads the raw input.
fn read_input() -> io::Result<String> {
    let mut buf = String::new();
    let _bytes_read = io::stdin().lock().read_to_string(&mut buf)?;
    Ok(buf)
}

/// Converts each character to a [Cell] and handles newlines correctly.
fn sanitize_input(input: &str) -> impl Iterator<Item = Cell> + Clone {
    input.chars().filter(|ch| *ch != '\r').map(Cell::new)
}

/// The main Logic for this CLI tool.
fn run<R, W>(
    writer: &mut W,
    input: &str,
    rng: &mut R,
    decryption_probability: f64,
    first_render_delay: Duration,
    interactive: bool,
) -> Result<Vec<Cell>, Box<dyn error::Error>>
where
    R: Rng,
    W: io::Write,
{
    let original_text = sanitize_input(input);
    let mut encrypted_text = encrypt_text(original_text.clone(), rng);

    let is_running = Arc::new(AtomicBool::new(true));
    let event_handle = interactive.then(|| spawn_event_handler(&is_running));
    render_slowly(writer, &encrypted_text, &is_running, first_render_delay)?;

    decryption(
        writer,
        original_text.collect(),
        &mut encrypted_text,
        &is_running,
        rng,
        decryption_probability,
    )?;

    is_running.store(false, Ordering::Release);
    if let Some(handle) = event_handle {
        handle
            .join()
            .map_err(|_err| "Couldn't join the event listening thread")?;
    }
    Ok(encrypted_text)
}

fn main() -> Result<(), Box<dyn error::Error>> {
    // If nothing to be encrypted just return immediately
    if io::stdin().lock().is_terminal() {
        return Ok(());
    }

    let mut writer = io::stdout().lock();
    terminal::enable_raw_mode()?;
    crossterm::execute!(writer, Hide)?;

    let buf = read_input()?;
    let mut rng = rand::rng();
    let interactive = writer.is_terminal();
    drop(run(
        &mut writer,
        &buf,
        &mut rng,
        DECRYPTION_PROBABILITY,
        FIRST_RENDER_DELAY,
        interactive,
    )?);

    crossterm::execute!(writer, Show)?;
    terminal::disable_raw_mode()?;
    Ok(())
}

/// The decryption process.
fn decryption<R, W>(
    writer: &mut W,
    mut original_text: Vec<Cell>,
    encrypted_text: &mut Vec<Cell>,
    is_running: &Arc<AtomicBool>,
    rng: &mut R,
    decryption_probability: f64,
) -> io::Result<()>
where
    R: Rng,
    W: io::Write,
{
    let newline_count = original_text.iter().filter(|x| x.content == '\n').count();

    let mut iterations_to_skip_decryption = DECRYPTION_SKIPPING_ITERATIONS;

    while is_running.load(Ordering::Acquire) {
        thread::sleep(RENDER_DELAY);

        for cell in &mut *encrypted_text {
            cell.update(rng);
        }
        crossterm::execute!(
            writer,
            MoveToPreviousLine(newline_count.try_into().unwrap_or(u16::MAX))
        )?;
        for cell in &mut *encrypted_text {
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
        if rng.random_bool(decryption_probability)
            && let Some(encrypted) = encrypted_text.get_mut(idx)
            && let Some(original) = original_text.get_mut(idx)
        {
            mem::swap(encrypted, original);
        }
    }
    Ok(())
}

/// The first encrypted render.
fn render_slowly<W>(
    writer: &mut W,
    text: &[Cell],
    is_running: &Arc<AtomicBool>,
    delay: Duration,
) -> io::Result<()>
where
    W: io::Write,
{
    for cell in text {
        if !is_running.load(Ordering::Acquire) {
            break;
        }
        cell.print(writer)?;
        thread::sleep(delay);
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

#[cfg(test)]
mod tests {
    use crate::{DECRYPTION_PROBABILITY, cell::Cell, run};
    use core::time::Duration;
    use rand::{Rng, SeedableRng as _, rngs::ChaCha8Rng};
    use rstest::{fixture, rstest};
    use std::io::{self, Write};

    #[fixture]
    const fn writer() -> impl Write {
        io::empty()
    }

    #[fixture]
    fn rng(#[default(2)] seed: u64) -> impl Rng {
        ChaCha8Rng::seed_from_u64(seed)
    }

    #[rstest]
    fn correct_result<W, R>(mut writer: W, mut rng: R)
    where
        W: Write,
        R: Rng,
    {
        const INPUT: &str = "w
    asd ei";
        const EXPECTED: [Cell; 12] = [
            Cell::new('w'),
            Cell::new('\n'),
            Cell::new(' '),
            Cell::new(' '),
            Cell::new(' '),
            Cell::new(' '),
            Cell::new('a'),
            Cell::new('s'),
            Cell::new('d'),
            Cell::new(' '),
            Cell::new('e'),
            Cell::new('i'),
        ];

        let dec = run(
            &mut writer,
            INPUT,
            &mut rng,
            DECRYPTION_PROBABILITY,
            Duration::ZERO,
        )
        .unwrap();

        assert_eq!(dec, EXPECTED);
    }

    #[rstest]
    #[case::empty("")]
    #[case::blanks("       ")]
    #[case::newlines("\n\n\n\n\n\n")]
    #[case::emojis("\u{1f980}")]
    fn different_inputs<W, R>(mut writer: W, mut rng: R, #[case] input: &str)
    where
        W: Write,
        R: Rng,
    {
        drop(
            run(
                &mut writer,
                input,
                &mut rng,
                DECRYPTION_PROBABILITY,
                Duration::ZERO,
            )
            .unwrap(),
        );
    }
}
