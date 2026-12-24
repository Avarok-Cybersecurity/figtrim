//! Formats `f32` and `f64` as short decimal text: 6 significant digits for `f32`, 15 for
//! `f64`, with trailing zeros dropped. A drop-in replacement for the `dtoa-short` crate 0.4.0:
//! the same items, signatures, text and [`Notation`] for every input.
//!
//! ```
//! let mut s = String::new();
//! let notation = figtrim::write(&mut s, 0.1_f64 + 0.2).unwrap();
//! assert_eq!(s, "0.3");
//! assert_eq!(notation, figtrim::Notation { decimal_point: true, scientific: false });
//! ```
//!
//! The text is produced in one pass into a stack buffer and handed to the destination in one
//! [`write_str`](core::fmt::Write::write_str) call. Nothing is allocated and nothing is
//! written when formatting fails. For the dtoa-short 0.3 interface (which `cssparser` uses),
//! see [`v0_3`].
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod float;
mod grisu;
mod pow10;
mod round;
mod text;
pub mod v0_3;
mod word;

use core::fmt::{self, Write};
use float::Format;

/// The shape of the text that was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notation {
    /// The text contains a decimal point (`.`).
    pub decimal_point: bool,
    /// The text uses E-notation (`1e21`, `1.5e-7`).
    pub scientific: bool,
}

/// Why a value could not be formatted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The value is NaN or an infinity. Nothing was written.
    NonFinite,
    /// The destination returned an error.
    Format(fmt::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NonFinite => f.write_str("cannot format a non-finite number"),
            Error::Format(e) => fmt::Display::fmt(e, f),
        }
    }
}

impl From<fmt::Error> for Error {
    fn from(e: fmt::Error) -> Self {
        Error::Format(e)
    }
}

/// The result of formatting a value: the notation used, or why nothing was written.
pub type DtoaResult = Result<Notation, Error>;

mod sealed {
    pub trait Sealed: crate::float::Format {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A float that can be formatted with reduced precision: `f32` (6 significant digits) and
/// `f64` (15). Sealed: it cannot be implemented outside this crate.
pub trait Floating: sealed::Sealed {
    /// Formats the value into `dest` and returns the notation used. Returns
    /// [`Error::NonFinite`] without writing anything for NaN or an infinity.
    fn write<W: Write>(self, dest: &mut W) -> DtoaResult;

    /// Formats the value into `dest` without checking that it is finite. For NaN or an
    /// infinity the text is a well-formed but unspecified number; use [`Floating::write`] to
    /// reject those.
    ///
    /// ```
    /// use figtrim::Floating;
    /// let mut s = String::new();
    /// 1.25_f64.write_unchecked(&mut s).unwrap();
    /// assert_eq!(s, "1.25");
    /// ```
    fn write_unchecked<W: Write>(self, dest: &mut W) -> Result<Notation, fmt::Error>;
}

impl<F: sealed::Sealed> Floating for F {
    #[inline]
    fn write<W: Write>(self, dest: &mut W) -> DtoaResult {
        if !self.is_finite() {
            return Err(Error::NonFinite);
        }
        Ok(self.write_unchecked(dest)?)
    }

    #[inline]
    fn write_unchecked<W: Write>(self, dest: &mut W) -> Result<Notation, fmt::Error> {
        let mut buf = [b'0'; text::MAX_LEN];
        let (len, notation) = format(self, &mut buf);
        // Validating the whole fixed-size buffer is cheaper than a variable-length slice of it.
        let s = core::str::from_utf8(&buf).map_err(|_| fmt::Error)?.get(..len).ok_or(fmt::Error)?;
        dest.write_str(s)?;
        Ok(notation)
    }
}

/// Formats `value` into `dest` and returns the notation used. Returns [`Error::NonFinite`]
/// without writing anything for NaN or an infinity.
///
/// ```
/// let mut s = String::new();
/// figtrim::write(&mut s, 1234567.0_f32).unwrap();
/// assert_eq!(s, "1234570");
/// ```
#[inline]
pub fn write<W: Write, V: Floating>(dest: &mut W, value: V) -> DtoaResult {
    value.write(dest)
}

/// The pure core: the text of `value` in `buf` (which arrives filled with `b'0'`), its
/// length and its notation.
#[inline(always)]
fn format<F: Format>(value: F, buf: &mut [u8; text::MAX_LEN]) -> (usize, Notation) {
    if value.is_zero() {
        return (1, Notation { decimal_point: false, scientific: false });
    }
    if let Some(n) = value.small_integer() {
        return text::integer(value.is_negative(), n, buf);
    }
    let source = grisu::digits::<F>(value.magnitude_bits());
    let decimal = round::shorten(source, F::PRECISION);
    text::layout(value.is_negative(), &decimal, buf)
}

#[cfg(test)]
mod tests;
