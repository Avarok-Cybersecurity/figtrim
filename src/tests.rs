//! Examples from docs/spec/02-output-format.md and 03-edge-cases.md.

extern crate std;
use crate::{write, Error, Floating, Notation};
use std::string::String;

fn text<V: Floating>(v: V) -> (String, Notation) {
    let mut s = String::new();
    let n = write(&mut s, v).unwrap();
    (s, n)
}

const PLAIN_INT: Notation = Notation { decimal_point: false, scientific: false };
const PLAIN_FRAC: Notation = Notation { decimal_point: true, scientific: false };
const SCI_INT: Notation = Notation { decimal_point: false, scientific: true };
const SCI_FRAC: Notation = Notation { decimal_point: true, scientific: true };

#[test]
fn f64_worked_examples() {
    for (v, s, n) in [
        (0.1 + 0.2, "0.3", PLAIN_FRAC),
        (2.0 / 3.0, "0.666666666666667", PLAIN_FRAC),
        (1234567890123456.0, "1234567890123460", PLAIN_INT),
        (core::f64::consts::SQRT_2, "1.4142135623731", PLAIN_FRAC),
        (999999999999999.6, "1000000000000000", PLAIN_INT),
        (9.999999999999999e20, "1000000000000000000000", PLAIN_INT),
        (9.999999999999995e-7, "10e-7", SCI_INT),
        (1e21, "1e21", SCI_INT),
        (1e20, "100000000000000000000", PLAIN_INT),
        (0.000001, "0.000001", PLAIN_FRAC),
        (1e-7, "1e-7", SCI_INT),
        (1.5e-7, "1.5e-7", SCI_FRAC),
        (f64::MAX, "1.79769313486232e308", SCI_FRAC),
        (5e-324, "5e-324", SCI_INT),
        (-123.456, "-123.456", PLAIN_FRAC),
        (1.0, "1", PLAIN_INT),
        (-0.0, "0", PLAIN_INT),
    ] {
        assert_eq!(text(v), (String::from(s), n), "{v:e}");
    }
    assert_eq!(text(f64::from_bits(0x3feffffffffffffb)).0, "1");
    assert_eq!(text(f64::from_bits(0x3eb0c6f7a0b5ed8b)).0, "10e-7");
    assert_eq!(text(f64::from_bits(0x3ff0000000000017)).0, "1.00000000000001");
}

#[test]
fn f32_worked_examples() {
    for (v, s, n) in [
        (1234567.0_f32, "1234570", PLAIN_INT),
        (1234565.0, "1234570", PLAIN_INT),
        (f32::from_bits(0x40000015), "2.00001", PLAIN_FRAC),
        (999999.5, "1000000", PLAIN_INT),
        (9.999999e-7, "10e-7", SCI_INT),
        (16777216.0, "16777200", PLAIN_INT),
        (f32::MAX, "3.40282e38", SCI_FRAC),
        (0.9999995, "1", PLAIN_INT),
        (1.0 / 3.0, "0.333333", PLAIN_FRAC),
        (f32::from_bits(0x27531ea7), "2.92987e-15", SCI_FRAC),
        (f32::from_bits(0x4c0e76c0), "37346000", PLAIN_INT),
        (f32::from_bits(0x0001768a), "1.34359e-40", SCI_FRAC),
        (f32::from_bits(0x40000a13), "2.00061", PLAIN_FRAC),
        (1e-45, "1e-45", SCI_INT),
    ] {
        assert_eq!(text(v), (String::from(s), n), "{v:e}");
    }
}

#[test]
fn non_finite_is_refused_and_writes_nothing() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut s = String::from("x");
        assert_eq!(write(&mut s, v), Err(Error::NonFinite));
        assert_eq!(s, "x");
    }
    let mut s = String::new();
    assert_eq!(write(&mut s, f32::NAN), Err(Error::NonFinite));
    assert!(s.is_empty());
}

#[test]
fn write_unchecked_prints_the_reference_numbers_for_non_finite() {
    for (v, s) in [
        (f64::NAN, "2.69653970229347e308"),
        (-f64::NAN, "2.69653970229347e308"),
        (f64::INFINITY, "1.79769313486232e308"),
        (f64::NEG_INFINITY, "-1.79769313486232e308"),
        (f64::from_bits(0x7fffffffffffffff), "3.59538626972463e308"),
    ] {
        let mut out = String::new();
        assert_eq!(v.write_unchecked(&mut out), Ok(SCI_FRAC));
        assert_eq!(out, s);
    }
    for (v, s) in [
        (f32::NAN, "5.10424e38"),
        (f32::INFINITY, "3.40282e38"),
        (f32::NEG_INFINITY, "-3.40282e38"),
    ] {
        let mut out = String::new();
        v.write_unchecked(&mut out).unwrap();
        assert_eq!(out, s);
    }
}

#[test]
fn error_display_texts() {
    assert_eq!(std::format!("{}", Error::NonFinite), "cannot format a non-finite number");
    assert_eq!(
        std::format!("{}", Error::Format(core::fmt::Error)),
        std::format!("{}", core::fmt::Error)
    );
}

#[test]
fn integer_log_formula_matches_the_float_one() {
    for x in -1650..=1650 {
        let dk = f64::from(x) * 0.301_029_995_663_981_14;
        let mut k = dk as i32;
        if dk - f64::from(k) > 0.0 {
            k += 1;
        }
        assert_eq!(crate::grisu::ceil_log10_pow2(x), k, "x = {x}");
    }
}

/// A writer that accepts at most `room` bytes in total and rejects (writing nothing) any call
/// that would exceed it, recording how often it was called.
struct Tight {
    room: usize,
    text: String,
    calls: usize,
}

impl core::fmt::Write for Tight {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.calls += 1;
        if self.text.len() + s.len() > self.room {
            return Err(core::fmt::Error);
        }
        self.text.push_str(s);
        Ok(())
    }
}

#[test]
fn writer_failure_is_reported_once_and_nothing_is_written() {
    for v in [-123.456f64, -1.7976931348623157e308, 1e21, 9.999999999999999e20, -2.5e-10] {
        let full = text(v).0;
        for room in 0..=full.len() + 1 {
            let mut w = Tight { room, text: String::new(), calls: 0 };
            let r = write(&mut w, v);
            assert_eq!(w.calls, 1, "one write_str call for {v:e}");
            if room < full.len() {
                assert_eq!(r, Err(Error::Format(core::fmt::Error)));
                assert!(w.text.is_empty());
            } else {
                assert_eq!(w.text, full);
                assert!(r.is_ok());
            }
        }
    }
}

#[test]
fn text_is_appended() {
    let mut s = String::from("abc");
    write(&mut s, 2.5f32).unwrap();
    assert_eq!(s, "abc2.5");
}

#[test]
fn v0_3_formats_non_finite_and_matches_the_root_for_finite() {
    let mut s = String::new();
    let n = crate::v0_3::write(&mut s, f32::NAN).unwrap();
    assert_eq!((s.as_str(), n), ("5.10424e38", SCI_FRAC));
    for v in [0.1f64, -1e21, 123456.0, 1e-7] {
        let mut a = String::new();
        let na = crate::v0_3::write(&mut a, v).unwrap();
        assert_eq!((a, na), text(v));
    }
}
