//! The dtoa-short 0.3 interface, for code written against 0.3.5 (such as `cssparser`, which
//! requires `dtoa-short = "0.3"`).
//!
//! The text and [`Notation`] equal the crate root's for every finite value. The differences
//! are those of 0.3.5: the error type is [`core::fmt::Error`], and NaN and infinities are
//! formatted (as a well-formed number) instead of refused.
//!
//! ```
//! use figtrim::v0_3 as dtoa_short;
//! let mut s = String::new();
//! let n = dtoa_short::write(&mut s, 100.0_f32).unwrap();
//! assert_eq!((s.as_str(), n.decimal_point, n.scientific), ("100", false, false));
//! ```

use core::fmt::{self, Write};

pub use crate::Notation;

/// The result of formatting a value in the 0.3 interface.
pub type DtoaResult = Result<Notation, fmt::Error>;

/// A float that can be formatted with reduced precision, in the 0.3 interface: `f32` (6
/// significant digits) and `f64` (15). Sealed.
pub trait Floating: crate::Floating {
    /// Formats the value into `dest` and returns the notation used. NaN and infinities are
    /// formatted as a well-formed but unspecified number.
    fn write<W: Write>(self, dest: &mut W) -> DtoaResult;
}

impl<F: crate::Floating> Floating for F {
    #[inline]
    fn write<W: Write>(self, dest: &mut W) -> DtoaResult {
        crate::Floating::write_unchecked(self, dest)
    }
}

/// Formats `value` into `dest` and returns the notation used (the 0.3 interface).
#[inline]
pub fn write<W: Write, V: Floating>(dest: &mut W, value: V) -> DtoaResult {
    Floating::write(value, dest)
}
