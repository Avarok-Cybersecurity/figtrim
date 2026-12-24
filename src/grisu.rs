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
        Fp {
            f: sig.wrapping_add(hidden),
            e: biased - F::EXP_BIAS - F::SIG_BITS as i32,
        }
    } else {
        Fp {
            f: sig,
            e: 1 - F::EXP_BIAS - F::SIG_BITS as i32,
        }
    }
}

#[inline(always)]
fn normalize<W: Word>(v: Fp<W>) -> Fp<W> {
    let s = v.f.leading_zeros();
    Fp {
        f: v.f << s,
        e: v.e - s as i32,
    }
}

/// The lower and upper boundaries of the rounding interval, both at the upper one's exponent.
#[inline(always)]
fn boundaries<F: Format>(v: Fp<F::W>) -> (Fp<F::W>, Fp<F::W>) {
    let one = F::W::ONE;
    let plus = normalize(Fp {
        f: (v.f << 1).wrapping_add(one),
        e: v.e - 1,
    });
    let minus = if v.f == one << F::SIG_BITS {
        Fp {
            f: (v.f << 2).wrapping_sub(one),
            e: v.e - 2,
        }
    } else {
        Fp {
            f: (v.f << 1).wrapping_sub(one),
            e: v.e - 1,
        }
    };
    (
        Fp {
            f: minus.f << (minus.e - plus.e) as u32,
            e: plus.e,
        },
        plus,
    )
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
    let power = Fp {
        f: F::pow10_f(index),
        e: F::pow10_e(index),
    };
    (power, -(F::MIN_POW10 + ((index as i32) << 3)))
}

#[inline(always)]
fn mul<F: Format>(a: Fp<F::W>, b: Fp<F::W>) -> Fp<F::W> {
    Fp {
        f: a.f.mul_hi_round(b.f),
        e: a.e + b.e + F::WORD_BITS,
    }
}

#[inline(always)]
fn count_digits(n: u32) -> i32 {
    let mut count = 1;
    let mut bound = 10;
    while count < 9 && n >= bound {
        count += 1;
        bound *= 10;
    }
    count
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
    generate::<F>(
        high.wrapping_sub(w.f),
        Fp { f: high, e: wp.e },
        high.wrapping_sub(low),
        k,
    )
}

#[inline(always)]
fn generate<F: Format>(wp_w: F::W, mp: Fp<F::W>, mut delta: F::W, k: i32) -> Digits {
    let limit = F::PRECISION + 1;
    let shift = (-mp.e) as u32;
    let one = F::W::ONE << shift;
    let mask = one.wrapping_sub(F::W::ONE);
    let mut p1 = (mp.f >> shift).low_u32();
    let mut p2 = mp.f & mask;
    let mut kappa = count_digits(p1);
    let mut value = 0u64;
    let mut count = 0u32;
    while kappa > 0 {
        let div = F::small_pow10(kappa as u32 - 1).low_u32();
        let d = p1 / div;
        p1 %= div;
        if d != 0 || count != 0 {
            value = value * 10 + u64::from(d);
            count += 1;
        }
        kappa -= 1;
        let rest = (F::W::from_u32(p1) << shift).wrapping_add(p2);
        if rest <= delta {
            let ten_kappa = F::small_pow10(kappa as u32) << shift;
            let value = weed(value, delta, rest, ten_kappa, wp_w);
            return Digits {
                value,
                count,
                exp: k + kappa,
            };
        }
        if count == limit {
            return Digits {
                value,
                count,
                exp: k + kappa,
            };
        }
    }
    loop {
        p2 = p2.wrapping_mul(F::W::from_u32(10));
        delta = delta.wrapping_mul(F::W::from_u32(10));
        let d = (p2 >> shift).low_u32() as u8;
        if d != 0 || count != 0 {
            value = value * 10 + u64::from(d);
            count += 1;
        }
        p2 = p2 & mask;
        kappa -= 1;
        if p2 < delta {
            let index = -kappa;
            let scale = if index < 9 {
                F::small_pow10(index as u32)
            } else {
                F::W::from_u32(0)
            };
            let value = weed(value, delta, p2, one, wp_w.wrapping_mul(scale));
            return Digits {
                value,
                count,
                exp: k + kappa,
            };
        }
        if count == limit {
            return Digits {
                value,
                count,
                exp: k + kappa,
            };
        }
    }
}
