//! Any `f64` and `f32`, by its bits and as the nearest value to a decimal number: the text and the
//! notation are those of dtoa-short 0.4.0 and 0.3.5, the text reads back as the value to the digits
//! promised, and a destination that is full gives its error.
#![no_main]
use core::fmt::Write;
use libfuzzer_sys::fuzz_target;

/// A destination that takes at most this many bytes.
struct Room(usize);

impl Write for Room {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        self.0.checked_sub(text.len()).map(|left| self.0 = left).ok_or(core::fmt::Error)
    }
}

macro_rules! check {
    ($value:expr, $digits:expr, $smallest:expr) => {{
        let value = $value;
        let bits = value.to_bits();
        let (mut ours, mut theirs) = (String::new(), String::new());
        let a = figtrim::write(&mut ours, value).ok().map(|n| (n.decimal_point, n.scientific));
        let b = dtoa_short::write(&mut theirs, value).ok().map(|n| (n.decimal_point, n.scientific));
        assert_eq!((&ours, a), (&theirs, b), "0.4, bits {bits:#x}");
        assert_eq!(a.is_some(), value.is_finite());

        if value.is_finite() {
            let read: f64 = ours.parse().expect("a number");
            let (read, value) = (read, f64::from(value));
            let allowed = value.abs() * 0.55 * 10f64.powi(1 - $digits) + f64::from($smallest);
            assert!((read - value).abs() <= allowed || read.is_infinite(), "{ours} for {value:e}");
            assert!(figtrim::write(&mut Room(ours.len()), $value).is_ok(), "it fits exactly");
            assert!(figtrim::write(&mut Room(ours.len() - 1), $value).is_err(), "one byte short");
        }

        let (mut ours, mut theirs) = (String::new(), String::new());
        let a = figtrim::v0_3::write(&mut ours, value).map(|n| (n.decimal_point, n.scientific));
        let b = dtoa_short_03::write(&mut theirs, value).map(|n| (n.decimal_point, n.scientific));
        assert_eq!((ours, a), (theirs, b), "0.3, bits {bits:#x}");
    }};
}

fuzz_target!(|input: (u64, u64, i16)| {
    let (bits, digits, exponent) = input;
    check!(f64::from_bits(bits), 15, f64::from_bits(1));
    check!(f32::from_bits(bits as u32), 6, f32::from_bits(1));
    let decimal = |exponent: i16| format!("{digits}e{exponent}");
    check!(decimal(exponent % 350).parse::<f64>().expect("a number"), 15, f64::from_bits(1));
    check!(decimal(exponent % 65).parse::<f32>().expect("a number"), 6, f32::from_bits(1));
});
