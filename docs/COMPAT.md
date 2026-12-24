# Compatibility with dtoa-short

figtrim matches the public API of **dtoa-short 0.4.0** at its crate root and of **dtoa-short
0.3.5** in the `figtrim::v0_3` module. The behaviour column is checked by the differential tests
(`tests/differential.rs`), the oracle (`oracle/`, every one of the 2^32 `f32` values and more
than 200 million `f64` values) and dtoa-short's own test file (`compat/run-upstream-suite.sh`).
The behaviour being matched is specified in [spec/](spec/).

## Crate root: the 0.4.0 interface

| dtoa-short 0.4.0 item | figtrim | Same? | Notes |
|---|---|---|---|
| `struct Notation { pub decimal_point: bool, pub scientific: bool }` | `figtrim::Notation` | same | same fields, derives `Clone, Copy, Debug, PartialEq, Eq` and nothing else; `decimal_point` is true exactly when the text has a `.`, `scientific` when it uses E-notation |
| `enum Error { NonFinite, Format(core::fmt::Error) }` | `figtrim::Error` | same | same variants and derives; `Display` texts identical (`cannot format a non-finite number`, or the inner error's text); `From<core::fmt::Error>` |
| `type DtoaResult = Result<Notation, Error>` | `figtrim::DtoaResult` | same | |
| `trait Floating` with `write` and `write_unchecked` | `figtrim::Floating` | differs (supertrait) | implemented for `f32` and `f64` only, both methods with the same signatures and behaviour. dtoa-short's supertrait is `dtoa::Float`; figtrim's is a private sealing trait, so figtrim has no dependency. Code that only calls the methods or names `Floating` in a bound compiles unchanged; code that relies on `Floating` implying `dtoa::Float` does not. Neither trait can be implemented downstream |
| `Floating::write(self, &mut W) -> DtoaResult` | same | same | NaN and infinities return `Err(Error::NonFinite)` and write nothing |
| `Floating::write_unchecked(self, &mut W) -> Result<Notation, fmt::Error>` | same | same | for NaN and infinities the text is the same well-formed number dtoa-short prints (e.g. `5.10424e38` for `f32::NAN`) |
| `fn write<W: Write, V: Floating>(dest: &mut W, value: V) -> DtoaResult` | `figtrim::write` | same | destination first, value second |
| `no_std`, no features, no allocation | same | same | figtrim has no dependencies at all (dtoa-short depends on `dtoa` 1.x) |
| MSRV not declared (needs 1.68 through `dtoa` 1.0.11) | `rust-version = "1.65"` | differs | figtrim builds on older compilers |

## `figtrim::v0_3`: the 0.3.5 interface (what `cssparser` 0.38 requires)

| dtoa-short 0.3.5 item | figtrim | Same? | Notes |
|---|---|---|---|
| `struct Notation` | `figtrim::v0_3::Notation` (re-export of the root type) | same | |
| `type DtoaResult = Result<Notation, core::fmt::Error>` | `figtrim::v0_3::DtoaResult` | same | |
| `trait Floating` with `write` | `figtrim::v0_3::Floating` | differs (supertrait) | as above; implemented for `f32` and `f64` |
| `fn write<W: Write, V: Floating>(dest, value) -> DtoaResult` | `figtrim::v0_3::write` | same | NaN and infinities are formatted, as in 0.3.5 |

## Behaviour

| Behaviour | Same? | Evidence |
|---|---|---|
| Text and `Notation` for every `f32` | same | oracle `f32-all`: 4,294,967,296 values, 0 mismatches against 0.4.0 `write` / `write_unchecked` and 0.3.5 `write` |
| Text and `Notation` for `f64` | same on every value tested | oracle `f64-random` (200 million random bit patterns) and `f64-targeted` (powers of ten, thresholds, ties, carries, integers, subnormals, extremes, non-finite), 0 mismatches; property tests in `tests/differential.rs` |
| One `write_str` call per value; nothing written on any error; text appended | same | `src/tests.rs` |
| dtoa-short 0.4.0's own test file | same | 7 of 7 pass (`compat/run-upstream-suite.sh`, CI job `upstream suite`) |

The quirks are reproduced on purpose, because they are part of the observable output: digits come
from Grisu2 (not always the shortest), rounding is half-up on that digit string (`2.000005` gives
`2.00001`), the layout is chosen before rounding (`10e-7`, and 22-digit `1000000000000000000000`
for the largest `f64` below `1e21`), and `-0.0` prints `0`.
