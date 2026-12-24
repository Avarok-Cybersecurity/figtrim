//! Laying a rounded decimal out as text (docs/spec/02-output-format.md, section 5, steps 6
//! and 7). Pure: writes into a caller-owned byte buffer and returns the length used.

use crate::round::Decimal;
use crate::Notation;

/// Longest possible text: `-` + `0.` + six zeros + fifteen digits (24 bytes), rounded up.
pub(crate) const MAX_LEN: usize = 32;

static PAIRS: &[u8; 200] = b"\
    0001020304050607080910111213141516171819\
    2021222324252627282930313233343536373839\
    4041424344454647484950515253545556575859\
    6061626364656667686970717273747576777879\
    8081828384858687888990919293949596979899";

/// Writes the `count` decimal digits of `n` so that the last one lands at `out[end - 1]`.
#[inline(always)]
fn put_digits(out: &mut [u8; MAX_LEN], end: usize, mut n: u64, count: usize) {
    let mut i = end;
    let start = end - count;
    while i >= start + 2 {
        let pair = (n % 100) as usize * 2;
        n /= 100;
        out[i - 2] = PAIRS[pair];
        out[i - 1] = PAIRS[pair + 1];
        i -= 2;
    }
    if i > start {
        out[i - 1] = b'0' + n as u8;
    }
}

#[inline(always)]
fn put_exponent(out: &mut [u8; MAX_LEN], mut at: usize, exp: i32) -> usize {
    out[at] = b'e';
    at += 1;
    if exp < 0 {
        out[at] = b'-';
        at += 1;
    }
    let e = exp.unsigned_abs() as u64;
    let n = if e >= 100 {
        3
    } else if e >= 10 {
        2
    } else {
        1
    };
    put_digits(out, at + n, e, n);
    at + n
}

/// True when the layout is plain decimal: the leading source digit's exponent is in (-7, 20].
#[inline(always)]
fn is_plain(exp0: i32) -> bool {
    -7 < exp0 && exp0 <= 20
}

/// Lays out `d` (negated when `negative`) and returns the bytes used and the notation.
#[inline(always)]
pub(crate) fn layout(negative: bool, d: &Decimal, out: &mut [u8; MAX_LEN]) -> (usize, Notation) {
    let mut at = 0;
    if negative {
        out[0] = b'-';
        at = 1;
    }
    let count = d.count as usize;
    if !is_plain(d.exp0) {
        let point = count > 1;
        put_digits(out, at + count + usize::from(point), d.digits, count);
        if point {
            out[at] = out[at + 1];
            out[at + 1] = b'.';
            at += count + 1;
        } else {
            at += 1;
            if d.carried() {
                out[at] = b'0';
                at += 1;
            }
        }
        let len = put_exponent(out, at, d.exp0);
        return (
            len,
            Notation {
                decimal_point: point,
                scientific: true,
            },
        );
    }
    if d.point <= 0 {
        let zeros = (-d.point) as usize;
        out[at] = b'0';
        out[at + 1] = b'.';
        for z in &mut out[at + 2..at + 2 + zeros] {
            *z = b'0';
        }
        let end = at + 2 + zeros + count;
        put_digits(out, end, d.digits, count);
        return (
            end,
            Notation {
                decimal_point: true,
                scientific: false,
            },
        );
    }
    let int_len = d.point as usize;
    if int_len < count {
        let end = at + count + 1;
        put_digits(out, end, d.digits, count);
        out.copy_within(at + 1..at + 1 + int_len, at);
        out[at + int_len] = b'.';
        return (
            end,
            Notation {
                decimal_point: true,
                scientific: false,
            },
        );
    }
    put_digits(out, at + count, d.digits, count);
    for z in &mut out[at + count..at + int_len] {
        *z = b'0';
    }
    (
        at + int_len,
        Notation {
            decimal_point: false,
            scientific: false,
        },
    )
}
