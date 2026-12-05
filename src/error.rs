use std::fmt::{self, Display};

/// An error that can occur in this crate.
#[derive(Debug, PartialEq)]
pub struct Error {
    pub(crate) kind: ErrorKind,
}

impl std::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use ErrorKind::*;
        match self.kind {
            CheckDigit { expected, actual } => write!(
                f,
                "expected the check digit to equal `{expected}`, \
                 but got `{actual}`"
            ),
            Digit { value, position } => write!(
                f,
                "expected ASCII digit at position {position}, \
                but got `{value}`"
            ),
            EndOfInput { position } => write!(
                f,
                "expected value at position {position}, \
                but found end of input",
            ),
            Length { len } => {
                write!(
                    f,
                    "expected end of input, but `{len}` bytes remaining"
                )
            }
            Range => {
                write!(
                    f,
                    "expected orcid within range \
                    0000-0001-5000-0007 and 0000-0003-5000-0001, or \
                    0009-0000-0000-0000 and 0009-0010-0000-0000"
                )
            }
            Separator { expected, actual } => write!(
                f,
                "expected separator `{expected}`, but got `{actual}`"
            ),
        }
    }
}

/// The underlying kind of a [`Error`].
#[derive(Debug, PartialEq)]
pub(crate) enum ErrorKind {
    // An invalid check character
    CheckDigit { expected: u8, actual: u8 },
    // An invalid digit
    Digit { value: u8, position: usize },
    // The input is too small
    EndOfInput { position: usize },
    // The input too long
    Length { len: usize },
    // Outside the ORCID ranges
    Range,
    // A missing separator
    Separator { expected: u8, actual: u8 },
}
