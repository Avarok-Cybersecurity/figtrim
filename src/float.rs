//! The two float formats and the unsigned word each one is computed in.
//!
//! Every constant of a format lives here once; the digit generator and the text layout are
//! generic over [`Format`], so `f32` and `f64` share one implementation.

use crate::pow10;
use core::ops::{BitAnd, Mul, Shl, Shr, Sub};

/// The unsigned word a format's digit generation runs in (`u32` for `f32`, `u64` for `f64`).
pub trait Word:
    Copy
    + Ord
    + Sub<Output = Self>
    + BitAnd<Output = Self>
    + Shl<u32, Output = Self>
    + Shr<u32, Output = Self>
{
    const ONE: Self;
    fn leading_zeros(self) -> u32;
    /// The high word of `self * rhs`, rounded half-up on the discarded low word.
    fn mul_hi_round(self, rhs: Self) -> Self;
    fn wrapping_add(self, rhs: Self) -> Self;
    fn wrapping_sub(self, rhs: Self) -> Self;
    fn wrapping_mul(self, rhs: Self) -> Self;
    fn from_u32(v: u32) -> Self;
    /// The low 32 bits (truncating).
    fn low_u32(self) -> u32;
    /// A word twice as wide, wide enough for the word times a power of ten up to 10^16
    /// (`u64` for `u32`, `u128` for `u64`).
    type Wide: Copy
        + Ord
        + Sub<Output = Self::Wide>
        + Mul<Output = Self::Wide>
        + BitAnd<Output = Self::Wide>
        + Shl<u32, Output = Self::Wide>
        + Shr<u32, Output = Self::Wide>;
    fn widen(self) -> Self::Wide;
    fn wide_from_u64(v: u64) -> Self::Wide;
    /// The low bits of `v` (truncating).
    fn narrow(v: Self::Wide) -> Self;
    /// The low 64 bits of `v` (truncating).
    fn wide_low_u64(v: Self::Wide) -> u64;
}

impl Word for u32 {
    const ONE: Self = 1;
    type Wide = u64;
    #[inline(always)]
    fn widen(self) -> u64 {
        u64::from(self)
    }
    #[inline(always)]
    fn wide_from_u64(v: u64) -> u64 {
        v
    }
    #[inline(always)]
    fn narrow(v: u64) -> Self {
        v as u32
    }
    #[inline(always)]
    fn wide_low_u64(v: u64) -> u64 {
        v
    }
    #[inline(always)]
    fn leading_zeros(self) -> u32 {
        u32::leading_zeros(self)
    }
    #[inline(always)]
    fn mul_hi_round(self, rhs: Self) -> Self {
        ((u64::from(self) * u64::from(rhs) + (1 << 31)) >> 32) as u32
    }
    #[inline(always)]
    fn wrapping_add(self, rhs: Self) -> Self {
        u32::wrapping_add(self, rhs)
    }
    #[inline(always)]
    fn wrapping_sub(self, rhs: Self) -> Self {
        u32::wrapping_sub(self, rhs)
    }
    #[inline(always)]
    fn wrapping_mul(self, rhs: Self) -> Self {
        u32::wrapping_mul(self, rhs)
    }
    #[inline(always)]
    fn from_u32(v: u32) -> Self {
        v
    }
    #[inline(always)]
    fn low_u32(self) -> u32 {
        self
    }
}

impl Word for u64 {
    const ONE: Self = 1;
    type Wide = u128;
    #[inline(always)]
    fn widen(self) -> u128 {
        u128::from(self)
    }
    #[inline(always)]
    fn wide_from_u64(v: u64) -> u128 {
        u128::from(v)
    }
    #[inline(always)]
    fn narrow(v: u128) -> Self {
        v as u64
    }
    #[inline(always)]
    fn wide_low_u64(v: u128) -> u64 {
        v as u64
    }
    #[inline(always)]
    fn leading_zeros(self) -> u32 {
        u64::leading_zeros(self)
    }
    #[inline(always)]
    fn mul_hi_round(self, rhs: Self) -> Self {
        ((u128::from(self) * u128::from(rhs) + (1 << 63)) >> 64) as u64
    }
    #[inline(always)]
    fn wrapping_add(self, rhs: Self) -> Self {
        u64::wrapping_add(self, rhs)
    }
    #[inline(always)]
    fn wrapping_sub(self, rhs: Self) -> Self {
        u64::wrapping_sub(self, rhs)
    }
    #[inline(always)]
    fn wrapping_mul(self, rhs: Self) -> Self {
        u64::wrapping_mul(self, rhs)
    }
    #[inline(always)]
    fn from_u32(v: u32) -> Self {
        u64::from(v)
    }
    #[inline(always)]
    fn low_u32(self) -> u32 {
        self as u32
    }
}

/// An IEEE-754 binary format: its field layout, cached powers of ten and output precision.
pub trait Format: Copy {
    type W: Word;
    /// Bits in [`Format::W`].
    const WORD_BITS: i32;
    /// Explicitly stored significand bits.
    const SIG_BITS: u32;
    const EXP_BIAS: i32;
    /// Significant decimal digits kept in the output (6 for `f32`, 15 for `f64`).
    const PRECISION: u32;
    /// Decimal exponent of the first cached power of ten.
    const MIN_POW10: i32;
    fn pow10_f(index: usize) -> Self::W;
    fn pow10_e(index: usize) -> i32;
    /// `10^i` in the word, for `i` in 0..=9.
    fn small_pow10(i: u32) -> Self::W;
    /// The bit pattern with the sign bit cleared.
    fn magnitude_bits(self) -> Self::W;
    fn is_zero(self) -> bool;
    /// `self < 0.0` (false for every NaN, so a negative NaN gets no sign).
    fn is_negative(self) -> bool;
    fn is_finite(self) -> bool;
    /// `|self|` when it is a whole number below `10^PRECISION` (then the source digits are
    /// exactly its decimal digits and nothing is rounded).
    fn small_integer(self) -> Option<u64>;
}

const SMALL_POW10_32: [u32; 10] =
    [1, 10, 100, 1_000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000, 1_000_000_000];

impl Format for f32 {
    type W = u32;
    const WORD_BITS: i32 = 32;
    const SIG_BITS: u32 = 23;
    const EXP_BIAS: i32 = 127;
    const PRECISION: u32 = 6;
    const MIN_POW10: i32 = pow10::MIN_POW10_32;
    #[inline(always)]
    fn pow10_f(index: usize) -> u32 {
        pow10::POW10_32_F[index]
    }
    #[inline(always)]
    fn pow10_e(index: usize) -> i32 {
        i32::from(pow10::POW10_32_E[index])
    }
    #[inline(always)]
    fn small_pow10(i: u32) -> u32 {
        SMALL_POW10_32[i as usize]
    }
    #[inline(always)]
    fn magnitude_bits(self) -> u32 {
        self.to_bits() & 0x7fff_ffff
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        self == 0.0
    }
    #[inline(always)]
    fn is_negative(self) -> bool {
        self < 0.0
    }
    #[inline(always)]
    fn is_finite(self) -> bool {
        f32::is_finite(self)
    }
    #[inline(always)]
    fn small_integer(self) -> Option<u64> {
        let a = f32::from_bits(self.to_bits() & 0x7fff_ffff);
        let n = a as u32;
        (a < 1e6 && n as f32 == a).then_some(u64::from(n))
    }
}

impl Format for f64 {
    type W = u64;
    const WORD_BITS: i32 = 64;
    const SIG_BITS: u32 = 52;
    const EXP_BIAS: i32 = 1023;
    const PRECISION: u32 = 15;
    const MIN_POW10: i32 = pow10::MIN_POW10_64;
    #[inline(always)]
    fn pow10_f(index: usize) -> u64 {
        pow10::POW10_64_F[index]
    }
    #[inline(always)]
    fn pow10_e(index: usize) -> i32 {
        i32::from(pow10::POW10_64_E[index])
    }
    #[inline(always)]
    fn small_pow10(i: u32) -> u64 {
        u64::from(SMALL_POW10_32[i as usize])
    }
    #[inline(always)]
    fn magnitude_bits(self) -> u64 {
        self.to_bits() & 0x7fff_ffff_ffff_ffff
    }
    #[inline(always)]
    fn is_zero(self) -> bool {
        self == 0.0
    }
    #[inline(always)]
    fn is_negative(self) -> bool {
        self < 0.0
    }
    #[inline(always)]
    fn is_finite(self) -> bool {
        f64::is_finite(self)
    }
    #[inline(always)]
    fn small_integer(self) -> Option<u64> {
        let a = f64::from_bits(self.to_bits() & 0x7fff_ffff_ffff_ffff);
        let n = a as u64;
        (a < 1e15 && n as f64 == a).then_some(n)
    }
}
