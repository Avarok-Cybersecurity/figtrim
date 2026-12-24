//! Cutting the source digits to the output precision: half-up on digit `PRECISION + 1`,
//! then trailing zeros dropped (docs/spec/02-output-format.md, section 5, steps 3 to 5).

use crate::grisu::Digits;

/// A rounded decimal `0.d1d2...dk * 10^point`, with the layout facts of its source digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Decimal {
    /// The significant digits as an integer, no trailing zeros.
    pub(crate) digits: u64,
    /// Number of significant digits.
    pub(crate) count: u32,
    /// Position of the decimal point, after any carry out of the first digit.
    pub(crate) point: i32,
    /// Exponent of the leading source digit, before rounding. Fixes the layout.
    pub(crate) exp0: i32,
}

impl Decimal {
    /// True when rounding carried out of the first digit (`point` moved one place).
    #[inline(always)]
    pub(crate) fn carried(&self) -> bool {
        self.point != self.exp0 + 1
    }
}

const POW10: [u64; 17] = [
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

#[inline(always)]
pub(crate) fn shorten(src: Digits, precision: u32) -> Decimal {
    let exp0 = src.exp + src.count as i32 - 1;
    let mut point = exp0 + 1;
    let mut digits = src.value;
    let mut count = src.count;
    if count > precision {
        let dropped = digits % 10;
        digits /= 10;
        count = precision;
        if dropped >= 5 {
            digits += 1;
            if digits == POW10[precision as usize] {
                digits = 1;
                count = 1;
                point += 1;
            }
        }
    }
    while digits % 10 == 0 {
        digits /= 10;
        count -= 1;
    }
    Decimal {
        digits,
        count,
        point,
        exp0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(value: u64, count: u32, exp: i32) -> Digits {
        Digits { value, count, exp }
    }

    #[test]
    fn short_strings_are_only_trimmed() {
        assert_eq!(
            shorten(d(1250, 4, -3), 6),
            Decimal {
                digits: 125,
                count: 3,
                point: 1,
                exp0: 0
            }
        );
    }

    #[test]
    fn digit_seven_five_rounds_up_even_after_an_even_digit() {
        // 2.000005 -> 2.00001
        assert_eq!(
            shorten(d(2_000_005, 7, -6), 6),
            Decimal {
                digits: 200_001,
                count: 6,
                point: 1,
                exp0: 0
            }
        );
    }

    #[test]
    fn digit_seven_four_truncates_and_trims() {
        // 1.0000004 -> 1
        assert_eq!(
            shorten(d(1_000_000, 7, -6), 6),
            Decimal {
                digits: 1,
                count: 1,
                point: 1,
                exp0: 0
            }
        );
    }

    #[test]
    fn all_nines_carry_moves_the_point_but_not_exp0() {
        // 9.999995e-7 -> 1e-6 by value, exp0 stays -7
        let r = shorten(d(9_999_995, 7, -13), 6);
        assert_eq!(
            r,
            Decimal {
                digits: 1,
                count: 1,
                point: -5,
                exp0: -7
            }
        );
        assert!(r.carried());
    }

    #[test]
    fn f64_precision_fifteen() {
        // 0.6666666666666666 -> 0.666666666666667
        let r = shorten(d(6_666_666_666_666_666, 16, -16), 15);
        assert_eq!(r.digits, 666_666_666_666_667);
        assert_eq!((r.count, r.point), (15, 0));
    }
}
