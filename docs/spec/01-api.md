# dtoa-short 0.4.0: the complete public API

Source of every signature: the rendered rustdoc item pages of 0.4.0 (generated locally with
`cargo doc --no-deps`, item pages only) plus black-box compile and run probes. The crate root
is the only module; there are no submodules and no re-exports. Sidebar inventory: one
struct, one enum, one trait, one function, one type alias. There are **no constants, no
macros, no statics**. There is no crate-level documentation text.

Paths below are `dtoa_short::<Item>`. `Write` always means `core::fmt::Write`
(the docs link resolves to `core::fmt::Write`, so `std::fmt::Write` is the same trait).

## `struct Notation`

```text
pub struct Notation {
    pub decimal_point: bool,
    pub scientific: bool,
}
```

- Doc summary: the form of the formatted number.
- `decimal_point`: true exactly when the written text contains a `.` character.
- `scientific`: true exactly when the written text uses E-notation (contains `e`).
- Both fields are public; the struct is **not** `#[non_exhaustive]` (downstream code builds it
  with a struct literal; the lab does this).
- Derived traits (from the trait-impl list): `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`
  (plus the compiler's `StructuralPartialEq`). **Not** implemented: `Default`, `Hash`,
  `PartialOrd`, `Ord`, `Display`.
- `Debug` output is the standard derive form, e.g. `Notation { decimal_point: true, scientific: false }`.
- Auto traits: `Send`, `Sync`, `Unpin`, `UnwindSafe`, `RefUnwindSafe`, `Freeze`.
- All four combinations occur in practice (`1` -> false/false, `1.5` -> true/false,
  `1e21` -> false/true, `1.5e-7` -> true/true). See `02-output-format.md` for when each is
  returned.

## `enum Error` (new in 0.4.0)

```text
pub enum Error {
    NonFinite,
    Format(core::fmt::Error),
}
```

- Doc summary: the error returned when formatting a float.
- `NonFinite`: the value is NaN or an infinity.
- `Format(core::fmt::Error)`: the destination writer returned an error.
- Not `#[non_exhaustive]`.
- Implemented traits: `Clone`, `Copy`, `Debug` (derive form: `NonFinite`, `Format(Error)`),
  `PartialEq`, `Eq` (plus `StructuralPartialEq`), `Display`, and
  **`From<core::fmt::Error> for Error`** (so `?` on a `fmt::Result` inside code returning
  `DtoaResult` converts to `Error::Format`).
- **Not** implemented: `std::error::Error` / `core::error::Error`, `Hash`, `Default`,
  `PartialOrd`, `Ord`.
- `Display` text, observed exactly:
  - `NonFinite` -> `cannot format a non-finite number`
  - `Format(e)` -> the `Display` text of the inner `core::fmt::Error`, which in the standard
    library is `an error occurred when formatting an argument` (that is, it delegates to the
    inner error rather than adding its own words).
- Auto traits as for `Notation`.

## `type DtoaResult`

```text
pub type DtoaResult = Result<Notation, Error>;
```

Doc summary: the result of formatting a number. (In 0.3.5 the error type was
`core::fmt::Error`; this changed in 0.4.0.)

## `trait Floating`

```text
pub trait Floating: dtoa::Float {
    fn write<W: Write>(self, dest: &mut W) -> DtoaResult;
    fn write_unchecked<W: Write>(self, dest: &mut W) -> Result<Notation, core::fmt::Error>;
}
```

- Doc summary: a float that can be formatted with reduced precision.
- Supertrait: **`dtoa::Float`** from the `dtoa` 1.x crate (the docs link resolves to
  `dtoa::Float` 1.0.11). `dtoa::Float` is itself sealed (`dtoa::Float: Sealed`, documented as
  "cannot be implemented for types outside of dtoa"), and is implemented only for `f32` and
  `f64`.
- Consequence: `Floating` is **effectively sealed**. A lab probe implementing `Floating` for a
  newtype fails to compile with E0277 "the trait bound `My: dtoa::Float` is not satisfied",
  and rustc itself labels it a sealed trait. Downstream crates cannot implement it; they can
  name it in bounds and call its methods.
- Both methods are required (no provided methods). The trait is not dyn-compatible (generic
  methods, `self` by value).
- Implementors: exactly **`f32`** and **`f64`** ("Implementations on Foreign Types"; the
  "Implementors" list is empty). `f32` uses 6 significant digits, `f64` uses 15.
- `write(self, dest)`: documented as formatting the number into `dest` and returning the
  notation used; returns `Err(Error::NonFinite)` **without writing anything** if the number
  is NaN or infinite, or `Err(Error::Format(_))` if writing to `dest` fails. Lab: for every
  non-finite `f32` pattern (all 2^24 − 2 NaNs and both infinities) and 2 M non-finite `f64`
  patterns, `write` returned `Err(NonFinite)` and the destination received zero calls.
- `write_unchecked(self, dest)`: documented as formatting without checking finiteness,
  returning the notation, or the destination's `core::fmt::Error` if writing fails. For NaN or
  infinity the documented output is "a well-formatted but unspecified numerical value"; the
  docs point to `write` for rejecting those. The rendered docs carry this example (paraphrased):
  writing `1.25_f64` with `write_unchecked` into an empty `String` yields `"1.25"`.
  The values actually printed for non-finite input are recorded in `02-output-format.md`
  section 8 (a replacement may match them for bit-exactness; the contract only promises a
  well-formed number).
- For finite input, `write` and `write_unchecked` write identical text and return identical
  `Notation`.

## `fn write`

```text
pub fn write<W: Write, V: Floating>(dest: &mut W, value: V) -> DtoaResult
```

Free-function form of `Floating::write`, argument order **destination first, value second**.
Same documented and observed behaviour as `value.write(dest)` (lab-compared on every row of
`03-edge-cases.md` and every random sample).

`W` is taken as `&mut W` with `W: Write` (implicitly `Sized`). Passing `&mut dyn Write`
requires `W = dyn Write`, which the implicit `Sized` bound refuses; callers pass a concrete
writer or `&mut &mut dyn Write`. Note `String` and `core::fmt::Formatter` implement `Write`,
so `dtoa_short::write(f, x)` works inside a `Display` impl.

## Writer interaction (observed, applies to `write`, `Floating::write`, `write_unchecked`)

- **Exactly one `write_str` call** per successful format, carrying the whole text
  (sign, digits, point, exponent) in one string. `write_char` and `write_fmt` are never called
  (recording writer, 20 representative values of both types).
- Text is **appended**: a `String` that already holds `"abc"` ends as `"abc2.5"` after writing
  `2.5`. Nothing is cleared or written before the number.
- Nothing is written for `Err(NonFinite)` (zero calls).
- **Failure**: with a writer that rejects any call that would take it past N bytes in total
  (writing nothing from the rejected call), for every N from 0 to the text length + 1, on
  eight values (f64 `-123.456`, `-1.7976931348623157e308`, `1e21`, `0.0`,
  `9.999999999999999e20`, `-2.5e-10`; f32 `-3.40282e38`, `1234567.0`): for every N smaller
  than the text length the result is `Err(Error::Format(core::fmt::Error))` from `write`
  (`Err(core::fmt::Error)` from `write_unchecked`), exactly one call was made, and **no
  bytes were written**; for N >= length the result is `Ok` with the full text. Because there
  is only one call, the formatter itself never produces a partial write; any partial content
  can come only from a writer that accepts part of a single `write_str` before failing.
- The error from the writer is propagated, never swallowed, and is not retried.
- No panics were observed on any input (2^32 `f32` patterns, 153 M `f64` patterns).

## Summary of item names (exact spelling, needed for a drop-in replacement)

`Notation` (fields `decimal_point`, `scientific`), `Error` (variants `NonFinite`,
`Format`), `DtoaResult`, `Floating` (methods `write`, `write_unchecked`), `write`.

## 0.3.5 API (what current cssparser compiles against; see `05-dependents.md`)

```text
pub struct Notation { pub decimal_point: bool, pub scientific: bool }   // same derives
pub type DtoaResult = Result<Notation, core::fmt::Error>;
pub trait Floating: dtoa::Float { fn write<W: Write>(self, dest: &mut W) -> DtoaResult; }
pub fn write<W: Write, V: Floating>(dest: &mut W, value: V) -> DtoaResult
```

No `Error` enum, no `write_unchecked`. 0.3.5 `write` behaves like 0.4.0 `write_unchecked`
for every input, including non-finite ones (lab-verified, see `02-output-format.md`).
