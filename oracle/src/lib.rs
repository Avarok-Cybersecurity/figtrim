//! Compares figtrim with dtoa-short 0.4.0 / 0.3.5 on a given value: text and notation, and
//! for non-finite values `write` refusing and `write_unchecked` matching.

use core::fmt::Write;

/// A fixed buffer that implements `fmt::Write`, so the comparison allocates nothing.
pub struct Buf {
    bytes: [u8; 64],
    len: usize,
}

impl Buf {
    pub fn new() -> Self {
        Buf {
            bytes: [0; 64],
            len: 0,
        }
    }
    pub fn clear(&mut self) {
        self.len = 0;
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).expect("formatters write ASCII")
    }
}

impl Default for Buf {
    fn default() -> Self {
        Self::new()
    }
}

impl Write for Buf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        if end > self.bytes.len() {
            return Err(core::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// One value's comparison scratch space.
#[derive(Default)]
pub struct Checker {
    ours: Buf,
    theirs: Buf,
}

macro_rules! checker_for {
    ($name:ident, $t:ty) => {
        impl Checker {
            /// None when figtrim agrees with dtoa-short on `v`, else a description.
            pub fn $name(&mut self, v: $t) -> Option<String> {
                self.ours.clear();
                self.theirs.clear();
                let ours = figtrim::write(&mut self.ours, v);
                let theirs = dtoa_short_04::write(&mut self.theirs, v);
                let agree = match (&ours, &theirs) {
                    (Ok(a), Ok(b)) => {
                        a.decimal_point == b.decimal_point
                            && a.scientific == b.scientific
                            && self.ours.as_str() == self.theirs.as_str()
                    }
                    (Err(figtrim::Error::NonFinite), Err(dtoa_short_04::Error::NonFinite)) => {
                        self.ours.len == 0 && self.theirs.len == 0 && self.unchecked_agrees(v)
                    }
                    _ => false,
                };
                if agree && self.v0_3_agrees(v) {
                    return None;
                }
                Some(format!(
                    "{} bits {:#x}: figtrim {:?} {:?} vs dtoa-short {:?} {:?}",
                    stringify!($t),
                    v.to_bits(),
                    self.ours.as_str(),
                    ours,
                    self.theirs.as_str(),
                    theirs
                ))
            }
        }
    };
}
checker_for!(check_f32, f32);
checker_for!(check_f64, f64);

trait Unchecked: Copy {
    fn ours(self, b: &mut Buf) -> Result<(bool, bool), ()>;
    fn theirs(self, b: &mut Buf) -> Result<(bool, bool), ()>;
    fn ours_v0_3(self, b: &mut Buf) -> Result<(bool, bool), ()>;
    fn theirs_v0_3(self, b: &mut Buf) -> Result<(bool, bool), ()>;
}

macro_rules! unchecked_for {
    ($t:ty) => {
        impl Unchecked for $t {
            fn ours(self, b: &mut Buf) -> Result<(bool, bool), ()> {
                figtrim::Floating::write_unchecked(self, b)
                    .map(|n| (n.decimal_point, n.scientific))
                    .map_err(|_| ())
            }
            fn theirs(self, b: &mut Buf) -> Result<(bool, bool), ()> {
                dtoa_short_04::Floating::write_unchecked(self, b)
                    .map(|n| (n.decimal_point, n.scientific))
                    .map_err(|_| ())
            }
            fn ours_v0_3(self, b: &mut Buf) -> Result<(bool, bool), ()> {
                figtrim::v0_3::write(b, self)
                    .map(|n| (n.decimal_point, n.scientific))
                    .map_err(|_| ())
            }
            fn theirs_v0_3(self, b: &mut Buf) -> Result<(bool, bool), ()> {
                dtoa_short_03::write(b, self)
                    .map(|n| (n.decimal_point, n.scientific))
                    .map_err(|_| ())
            }
        }
    };
}
unchecked_for!(f32);
unchecked_for!(f64);

impl Checker {
    fn unchecked_agrees<T: Unchecked>(&mut self, v: T) -> bool {
        self.ours.clear();
        self.theirs.clear();
        let a = v.ours(&mut self.ours);
        let b = v.theirs(&mut self.theirs);
        a.is_ok() && a == b && self.ours.as_str() == self.theirs.as_str()
    }

    /// The 0.3 interface against dtoa-short 0.3.5, finite or not.
    fn v0_3_agrees<T: Unchecked>(&mut self, v: T) -> bool {
        self.ours.clear();
        self.theirs.clear();
        let a = v.ours_v0_3(&mut self.ours);
        let b = v.theirs_v0_3(&mut self.theirs);
        a.is_ok() && a == b && self.ours.as_str() == self.theirs.as_str()
    }
}

/// xorshift64, seeded: reproducible random bit patterns.
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}
