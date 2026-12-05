use std::fmt::{self, Display};
use std::str::FromStr;

use crate::error::ErrorKind;
use crate::isni::Parser;
use crate::{Error, Isni};

const PREFIXES: [&[u8]; 2] = [b"https://orcid.org/", b"(orcid)"];

const RANGE1_LOWER: &[u8; 16] = b"0000000150000007";
const RANGE1_UPPER: &[u8; 16] = b"0000000350000001";
const RANGE2_LOWER: &[u8; 16] = b"0009000000000000";
const RANGE2_UPPER: &[u8; 16] = b"0009001000000000";

#[derive(Debug, PartialEq)]
pub struct Orcid(Isni);

impl Orcid {
    /// Creates a new Orcid from a byte slice.
    ///
    /// # Example
    ///
    /// ```rust
    /// use isni::Orcid;
    ///
    /// let _orcid = Orcid::new(b"0000-0002-1825-0097")?;
    /// let _orcid = Orcid::new(b"https://orcid.org/0000-0002-1694-233X")?;
    /// let _orcid = Orcid::new(b"(orcid)0000-0001-5109-3700")?;
    ///
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn new<I: AsRef<[u8]>>(input: I) -> Result<Self, Error> {
        let isni = Parser::new(&input)
            .with_prefixes(&PREFIXES)
            .with_separator(b'-')
            .parse()?;

        let orcid = Orcid(isni);
        orcid.validate()?;

        Ok(orcid)
    }

    /// This function verifies the validity of the provided ORCID by
    /// checking that the ISNI is within the ORCID ranges.
    #[cfg_attr(feature = "perf-inline", inline(always))]
    fn validate(&self) -> Result<(), Error> {
        let value = self.as_ref();

        if (value >= RANGE1_LOWER && value <= RANGE1_UPPER)
            || (value >= RANGE2_LOWER && value <= RANGE2_UPPER)
        {
            Ok(())
        } else {
            Err(Error {
                kind: ErrorKind::Range,
            })
        }
    }
}

impl AsRef<[u8]> for Orcid {
    fn as_ref(&self) -> &[u8] {
        &self.0.digits
    }
}

impl Display for Orcid {
    /// Format the ORCID in human-readable form (with hyphens).
    ///
    /// # Example
    ///
    /// ```rust
    /// use isni::Orcid;
    ///
    /// let orcid = Orcid::new(b"(orcid)0000-0001-5109-3700")?;
    /// assert_eq!(orcid.to_string(), "0000-0001-5109-3700");
    ///
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        unsafe {
            // SAFETY: The digits of an ISNI/ORCID are guaranteed to be
            // from the ASCII character set and can therefore be safely
            // interpreted as a Unicode string without validation.
            write!(
                f,
                "{}-{}-{}-{}",
                str::from_utf8_unchecked(&self.0.digits[0..4]),
                str::from_utf8_unchecked(&self.0.digits[4..8]),
                str::from_utf8_unchecked(&self.0.digits[8..12]),
                str::from_utf8_unchecked(&self.0.digits[12..16]),
            )
        }
    }
}

impl FromStr for Orcid {
    type Err = Error;

    /// Creates a new Orcid from a string slice.
    ///
    /// # Example
    ///
    /// ```rust
    /// use std::str::FromStr;
    ///
    /// use isni::Orcid;
    ///
    /// let _orcid = Orcid::from_str("0000-0002-1825-0097")?;
    /// let _orcid = Orcid::from_str("(orcid)0000-0001-5109-3700")?;
    /// let _orcid =
    ///     Orcid::from_str("https://orcid.org/0000-0002-1694-233X")?;
    ///
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_range() {
        assert_eq!(
            Orcid::new(b"0000-0001-2144-2113").unwrap_err(),
            Error {
                kind: ErrorKind::Range
            }
        );
    }
}
