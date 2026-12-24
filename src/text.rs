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

const PLAIN_INT: Notation = Notation { decimal_point: false, scientific: false };
const PLAIN_FRAC: Notation = Notation { decimal_point: true, scientific: false };

/// Lays out `d` (negated when `negative`) into `out`, which must arrive filled with `b'0'`
/// (so zero padding costs nothing), and returns the bytes used and the notation.
#[inline(always)]
pub(crate) fn layout(negative: bool, d: &Decimal, out: &mut [u8; MAX_LEN]) -> (usize, Notation) {
    let at = usize::from(negative);
    out[0] = if negative { b'-' } else { b'0' };
    let count = d.count as usize;
    if !is_plain(d.exp0) {
        let point = count > 1;
        put_digits(out, at + count + usize::from(point), d.digits, count);
        let mut end = at + 1 + usize::from(d.carried());
        if point {
            out[at] = out[at + 1];
            out[at + 1] = b'.';
            end = at + count + 1;
        }
        let len = put_exponent(out, end, d.exp0);
        return (len, Notation { decimal_point: point, scientific: true });
    }
    if d.point <= 0 {
        out[at + 1] = b'.';
        let end = at + 2 + (-d.point) as usize + count;
        put_digits(out, end, d.digits, count);
        return (end, PLAIN_FRAC);
    }
    let int_len = d.point as usize;
    if int_len < count {
        // All digits in place, then the fraction moved one byte right by a fixed-size copy
        // (int_len <= 14, so the 16-byte window stays inside the buffer).
        put_digits(out, at + count, d.digits, count);
        let from = at + int_len;
        let mut window = [0u8; 16];
        window.copy_from_slice(&out[from..from + 16]);
        out[from + 1..from + 17].copy_from_slice(&window);
        out[from] = b'.';
        return (at + count + 1, PLAIN_FRAC);
    }
    put_digits(out, at + count, d.digits, count);
    (at + int_len, PLAIN_INT)
}

/// Lays out a whole number `n` with 1 to 15 digits (negated when `negative`).
#[inline(always)]
pub(crate) fn integer(negative: bool, n: u64, out: &mut [u8; MAX_LEN]) -> (usize, Notation) {
    let at = usize::from(negative);
    out[0] = if negative { b'-' } else { b'0' };
    let mut count = 1;
    while count < 15 && n >= DECADES[count] {
        count += 1;
    }
    put_digits(out, at + count, n, count);
    (at + count, PLAIN_INT)
}

static DECADES: [u64; 15] = [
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
];
