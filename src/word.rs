//! The unsigned word each float format's digit generation runs in, and its double-width partner.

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
