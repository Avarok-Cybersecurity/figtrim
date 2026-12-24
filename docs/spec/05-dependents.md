# dtoa-short: its main dependent, cssparser

Determined from the crates.io sparse index and API, cssparser's rendered rustdoc item pages
(generated locally, item pages only), and black-box runs of cssparser 0.38.0 in the spec
author's scratch lab. **cssparser's source was not opened.**

## Who depends on dtoa-short

The crates.io reverse-dependency endpoint lists one direct dependent on 2026-12-24:
**cssparser** (requirement `^0.3`), 155.3 M all-time downloads, 63.8 M recent. dtoa-short's own
downloads (131 M all-time, 54 M recent) track cssparser's: cssparser is the reason the crate is
popular (Servo, Firefox's style system, lightningcss, resvg/usvg via their CSS layers).

## cssparser's requirement

| cssparser version | dtoa-short requirement | MSRV (`rust-version`) |
|---|---|---|
| 0.33.0 | `^0.3` | 1.63 |
| 0.34.0 | `^0.3` | 1.63 |
| 0.35.0 | `^0.3` | 1.63 |
| 0.36.0 | `^0.3` | 1.68 |
| 0.37.0 | `^0.3` | 1.71 |
| **0.38.0** (current, licence MPL-2.0) | **`^0.3`** (normal, non-optional, default features) | 1.85 |

So **current cssparser resolves dtoa-short 0.3.5, not 0.4.0**: `^0.3` excludes 0.4. A
replacement aimed at cssparser must offer the **0.3.5 API** (`DtoaResult = Result<Notation,
core::fmt::Error>`, `Floating` with only `write`, non-finite values printed rather than refused;
see `01-api.md`). A replacement that offers only the 0.4.0 API cannot be dropped into cssparser
0.38 through a `[patch]` without a version that matches `^0.3`.

## Which public items cssparser uses

The exact item paths cssparser names cannot be read off without its source, which the spec
author did not open. What the black box shows:

1. **The formatting function, for both `f32` and `f64`.** cssparser documents
   `impl ToCss for f32` and `impl ToCss for f64`. On 20 M random `f32` bit patterns and 5 M
   random `f64` bit patterns, `x.to_css_string()` was byte-identical to dtoa-short 0.3.5's
   `write` output for the same value (0 differences), including the 0.3.5 printing of NaN and
   infinity (`f32::NAN` -> `5.10424e38`, `f32::INFINITY` -> `3.40282e38`) and the quirks
   `10e-7` and `1234570`. Whether it calls the free `write` or `Floating::write` is not visible.
2. **Both `Notation` fields.** `Token::Number`, `Token::Percentage` and `Token::Dimension`
   with `int_value: None` append `.0` exactly when dtoa-short's text has neither a point nor
   E-notation: value `1.0` -> `1.0`, `100.0` -> `100.0`, `1234567.0_f32` -> `1234570.0`, but
   `1.5` -> `1.5`, `1e21` -> `1e21`, `1e-7` -> `1e-7`, `10e-7` -> `10e-7` (no `.0` after a
   scientific text even without a point). That is the behaviour of a caller that reads
   `Notation.decimal_point` and `Notation.scientific`. With `int_value: Some(5)` the token
   prints `5`.
3. **Negative zero is handled by cssparser, not dtoa-short.** dtoa-short prints `-0.0` as `0`;
   `Token::Number { value: -0.0, .. }` serialises as `-0`, and `f32::to_css_string` of `-0.0`
   as `0`. So cssparser adds the sign itself in token serialisation.
4. Percentages are multiplied by 100 before formatting (`unit_value 1.0` -> `100.0%`).
5. `color::serialize_color_alpha` does not show dtoa-short's text shape (alpha `1e21` printed
   as `1000000000000000000000`, small values print `0`), so it formats differently or rounds
   first; nothing about dtoa-short follows from it.

Items of the 0.3.5 API a drop-in replacement therefore needs for cssparser: the trait
`Floating` implemented for `f32` and `f64`, the function `write` (and/or the method
`Floating::write`), `Notation` with public `decimal_point` and `scientific`, and `DtoaResult`
as `Result<Notation, core::fmt::Error>`; the text must equal 0.3.5's byte for byte (which,
for finite input, equals 0.4.0's; `02-output-format.md` section 9).
