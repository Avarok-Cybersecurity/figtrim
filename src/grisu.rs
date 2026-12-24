//! Source digits: the Grisu2 digit string (Loitsch, PLDI 2010, in the form of Milo Yip's
//! `dtoa.h` and the MIT/Apache-2.0 `dtoa` 1.x crate), generated only as far as the rounding
//! step can see.
//!
//! The output rounds half-up on digit `PRECISION + 1`, so digits after that one never matter.
//! Grisu2's final adjustment ("round weed") only changes the last digit it generates, so when
//! generation has not stopped by digit `PRECISION + 1`, everything later is skipped. Word
//! arithmetic wraps exactly where the reference does in an optimised build.

use crate::float::{Format, Word};

#[derive(Clone, Copy)]
struct Fp<W> {
    f: W,
    e: i32,
}

/// At most `PRECISION + 1` leading source digits of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Digits {
    /// The digits as an integer (no leading zeros).
    pub(crate) value: u64,
    /// How many digits `value` holds.
    pub(crate) count: u32,
    /// Decimal exponent of the last digit: the digits stand for `value * 10^exp`.
    pub(crate) exp: i32,
}

#[inline(always)]
fn decompose<F: Format>(bits: F::W) -> Fp<F::W> {
    let hidden = F::W::ONE << F::SIG_BITS;
    let biased = (bits >> F::SIG_BITS).low_u32() as i32;
    let sig = bits & hidden.wrapping_sub(F::W::ONE);
    if biased != 0 {
        Fp { f: sig.wrapping_add(hidden), e: biased - F::EXP_BIAS - F::SIG_BITS as i32 }
    } else {
        Fp { f: sig, e: 1 - F::EXP_BIAS - F::SIG_BITS as i32 }
    }
}

#[inline(always)]
fn normalize<W: Word>(v: Fp<W>) -> Fp<W> {
    let s = v.f.leading_zeros();
    Fp { f: v.f << s, e: v.e - s as i32 }
}

/// The lower and upper boundaries of the rounding interval, both at the upper one's exponent.
#[inline(always)]
fn boundaries<F: Format>(v: Fp<F::W>) -> (Fp<F::W>, Fp<F::W>) {
    let one = F::W::ONE;
    let plus = normalize(Fp { f: (v.f << 1).wrapping_add(one), e: v.e - 1 });
    let minus = if v.f == one << F::SIG_BITS {
        Fp { f: (v.f << 2).wrapping_sub(one), e: v.e - 2 }
    } else {
        Fp { f: (v.f << 1).wrapping_sub(one), e: v.e - 1 }
    };
    (Fp { f: minus.f << (minus.e - plus.e) as u32, e: plus.e }, plus)
}

/// `ceil(x * log10(2))` for |x| <= 1650.
#[inline(always)]
pub(crate) fn ceil_log10_pow2(x: i32) -> i32 {
    ((x * 78_913) >> 18) + i32::from(x != 0)
}

/// The cached power of ten for a boundary exponent `e`, and its negated decimal exponent.
#[inline(always)]
fn cached_power<F: Format>(e: i32) -> (Fp<F::W>, i32) {
    let k = ceil_log10_pow2(3 - F::WORD_BITS - e) - (F::MIN_POW10 + 1);
    let index = ((k >> 3) + 1) as usize;
    let power = Fp { f: F::pow10_f(index), e: F::pow10_e(index) };
    (power, -(F::MIN_POW10 + ((index as i32) << 3)))
}

#[inline(always)]
fn mul<F: Format>(a: Fp<F::W>, b: Fp<F::W>) -> Fp<F::W> {
    Fp { f: a.f.mul_hi_round(b.f), e: a.e + b.e + F::WORD_BITS }
}

const SMALL_POW10: [u32; 10] =
    [1, 10, 100, 1_000, 10_000, 100_000, 1_000_000, 10_000_000, 100_000_000, 1_000_000_000];

/// Decimal digits of `n`, at least 1 and at most 9 (Grisu2's integer part is below 10^9).
#[inline(always)]
fn count_digits(n: u32) -> i32 {
    let t = ((32 - (n | 1).leading_zeros()) * 1233) >> 12;
    let d = t + 1 - u32::from(n < SMALL_POW10[t as usize]);
    d.min(9) as i32
}

/// Where Grisu2 stops in the integer digits of `p1` (`n` of them) when the remainder may be
/// at most `t`: the largest position `j < n` with `p1 mod 10^j <= t`. That remainder only
/// grows with `j`, so every `j` with `10^j <= t + 1` qualifies and the search walks upward from
/// there. (A branch-free count of zero digits measured slower on CSS-like values.)
#[inline(always)]
fn integer_stop(p1: u32, n: i32, t: u32) -> i32 {
    let mut j = count_digits(t.saturating_add(1)) - 1;
    while j + 1 < n && p1 % SMALL_POW10[j as usize + 1] <= t {
        j += 1;
    }
    j.min(n - 1)
}

/// Grisu2's final adjustment of the last generated digit, applied to `value`.
#[inline(always)]
fn weed<W: Word>(mut value: u64, delta: W, mut rest: W, ten_kappa: W, wp_w: W) -> u64 {
    while rest < wp_w
        && delta.wrapping_sub(rest) >= ten_kappa
        && (rest.wrapping_add(ten_kappa) < wp_w
            || wp_w.wrapping_sub(rest) > rest.wrapping_add(ten_kappa).wrapping_sub(wp_w))
    {
        value -= 1;
        rest = rest.wrapping_add(ten_kappa);
    }
    value
}

/// The leading source digits of a positive value given by its magnitude bits.
#[inline]
pub(crate) fn digits<F: Format>(bits: F::W) -> Digits {
    let v = decompose::<F>(bits);
    let (minus, plus) = boundaries::<F>(v);
    let (power, k) = cached_power::<F>(plus.e);
    let w = mul::<F>(normalize(v), power);
    let wp = mul::<F>(plus, power);
    let wm = mul::<F>(minus, power);
    let high = wp.f.wrapping_sub(F::W::ONE);
    let low = wm.f.wrapping_add(F::W::ONE);
    generate::<F>(high.wrapping_sub(w.f), Fp { f: high, e: wp.e }, high.wrapping_sub(low), k)
}

#[inline(always)]
fn generate<F: Format>(wp_w: F::W, mp: Fp<F::W>, delta: F::W, k: i32) -> Digits {
    let limit = F::PRECISION + 1;
    let shift = (-mp.e) as u32;
    let one = F::W::ONE << shift;
    let mask = one.wrapping_sub(F::W::ONE);
    let p1 = (mp.f >> shift).low_u32();
    let p2 = mp.f & mask;
    let mut value = 0u64;
    let mut count = 0u32;
    if p1 != 0 {
        let n = count_digits(p1);
        if p2 <= delta {
            let j = integer_stop(p1, n, ((delta.wrapping_sub(p2)) >> shift).low_u32());
            let digits = (n - j) as u32;
            if digits <= limit {
                let div = F::small_pow10(j as u32).low_u32();
                let rest = (F::W::from_u32(p1 % div) << shift).wrapping_add(p2);
                let ten_kappa = F::small_pow10(j as u32) << shift;
                let value = weed(u64::from(p1 / div), delta, rest, ten_kappa, wp_w);
                return Digits { value, count: digits, exp: k + j };
            }
        }
        if n as u32 >= limit {
            let cut = n as u32 - limit;
            return Digits {
                value: u64::from(p1 / F::small_pow10(cut).low_u32()),
                count: limit,
                exp: k + cut as i32,
            };
        }
        value = u64::from(p1);
        count = n as u32;
    }
    fraction::<F>(value, count, p2, delta, shift, wp_w, k)
}

static POW10: [u64; 17] = [
    1,
    10,
    100,
    1_000,
    10_000,
    100_000,
    1_000_000,
    10_000_000,
    100_000_000,
    1_000_000_000,
    10_000_000_000,
    100_000_000_000,
    1_000_000_000_000,
    10_000_000_000_000,
    100_000_000_000_000,
    1_000_000_000_000_000,
    10_000_000_000_000_000,
];

/// The fraction phase without a loop per digit. Grisu2 emits digits of `p2 / 2^shift` and
/// stops at the first `j` where the remainder of `p2 * 10^j` is below `delta * 10^j`. Once
/// true that test stays true for every larger `j` (the remainder grows at most tenfold), so
/// the search can stop at the first `j` that passes. Exact arithmetic in a double-width word
/// equals the reference's wrapping word arithmetic up to the stop, where no product has
/// wrapped yet.
#[inline(always)]
fn fraction<F: Format>(
    value: u64,
    count: u32,
    p2: F::W,
    delta: F::W,
    shift: u32,
    wp_w: F::W,
    k: i32,
) -> Digits {
    let room = F::PRECISION + 1 - count;
    let one = F::W::wide_from_u64(1);
    let (p2, delta) = (p2.widen(), delta.widen());
    let mask = (one << shift) - one;
    let mut j = 1;
    while j <= room {
        let p = F::W::wide_from_u64(POW10[j as usize]);
        if (p2 * p) & mask < delta * p {
            break;
        }
        j += 1;
    }
    if j > room {
        let p = POW10[room as usize];
        let block = F::W::wide_low_u64((p2 * F::W::wide_from_u64(p)) >> shift);
        return Digits { value: value * p + block, count: count + room, exp: k - room as i32 };
    }
    let p = POW10[j as usize];
    let scaled = p2 * F::W::wide_from_u64(p);
    let rest = F::W::narrow(scaled & mask);
    let scale = if j < 9 { F::small_pow10(j) } else { F::W::from_u32(0) };
    let digits = value * p + F::W::wide_low_u64(scaled >> shift);
    let delta = F::W::narrow(delta * F::W::wide_from_u64(p));
    let value = weed(digits, delta, rest, F::W::ONE << shift, wp_w.wrapping_mul(scale));
    Digits { value, count: count + j, exp: k - j as i32 }
}
