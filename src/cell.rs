use crate::ENCRYPTION_CHARACTERS;
use crossterm::{
    cursor::MoveToColumn,
    style::{Color, Print, ResetColor, SetForegroundColor},
};
use rand::{Rng, seq::IndexedRandom as _};
use std::io;

/// The State of a character.
#[expect(
    clippy::redundant_pub_crate,
    reason = "It should only be visible within the crate"
)]
#[derive(Debug, PartialEq)]
pub(crate) struct Cell {
    /// The character to be represented.
    pub content: char,

    /// Encryption state of the character.
    pub encrypted: bool,
}

impl Cell {
    /// Computes the color of the cell.
    const fn color(&self) -> Color {
        if self.encrypted {
            Color::White
        } else {
            Color::Rgb {
                r: 59,
                g: 153,
                b: 255,
            }
        }
    }

    /// First encryption of the Cell.
    pub(crate) fn encrypt<R>(&mut self, rand: &mut R)
    where
        R: Rng,
    {
        if !self.content.is_whitespace()
            && let Some(enc) = ENCRYPTION_CHARACTERS.choose(rand)
        {
            self.content = *enc;
            self.encrypted = true;
        }
    }

    /// Creates an unencrypted Cell.
    pub(crate) const fn new(content: char) -> Self {
        Self {
            content,
            encrypted: false,
        }
    }

    /// Prints the Cell correctly depending on its state.
    pub(crate) fn print<W>(&self, writer: &mut W) -> io::Result<()>
    where
        W: io::Write,
    {
        if self.content == '\n' {
            crossterm::execute!(writer, Print(self.content), MoveToColumn(0))
        } else {
            crossterm::execute!(
                writer,
                SetForegroundColor(self.color()),
                Print(self.content),
                ResetColor
            )
        }
    }

    /// Updates the Cell's content if it is encrypted.
    pub(crate) fn update<R>(&mut self, rand: &mut R)
    where
        R: Rng,
    {
        if self.encrypted
            && let Some(enc) = ENCRYPTION_CHARACTERS.choose(rand)
        {
            self.content = *enc;
        }
    }
}
