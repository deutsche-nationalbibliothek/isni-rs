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
            Separator { expected, actual } => write!(
                f,
                "expected separator `{expected}`, but got `{actual}`"
            ),
            Length { len } => {
                write!(
                    f,
                    "expected end of input, but `{len}` bytes remaining"
                )
            }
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
    // A missing separator
    Separator { expected: u8, actual: u8 },
    // The input too long
    Length { len: usize },
}
