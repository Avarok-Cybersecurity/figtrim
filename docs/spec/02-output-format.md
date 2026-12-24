# dtoa-short 0.4.0: the output contract

Everything in this file was determined black-box in the spec author's scratch lab by calling
the published crate and recording what it wrote, then checked by an independent model (the
algorithm in section 5, written by the spec author) against the crate on every `f32` bit
pattern and on more than 153 million `f64` bit patterns, with **zero mismatches** in text and
in the returned `Notation` (section 9).

Notation used here: for a finite non-zero decimal digit string `D = d1 d2 ... dk` (no leading
or trailing zeros) and an integer `P`, the pair `(D, P)` stands for the value
`0.d1d2...dk × 10^P`. `E = P − 1` is the exponent of the leading digit (the exponent in
`d1.d2...dk × 10^E`). `N` is the precision: **N = 6 for `f32`, N = 15 for `f64`**.

## 1. Summary of the rules

1. Non-finite input: `write` / `Floating::write` return `Err(Error::NonFinite)` and write
   nothing. (`write_unchecked` formats anyway; section 8.)
2. Zero and negative zero print `0` (no sign, no point), `Notation { decimal_point: false, scientific: false }`.
3. The **source digits** are the significant digits that the `dtoa` 1.x crate prints for the
   value **in its own type** (an `f32` is printed as an `f32`, not widened to `f64`). Those
   are Grisu2 digits: they round-trip but are **not always the shortest** round-trip digits,
   and not always the closest to the exact binary value (section 3).
4. The **layout** (plain decimal or E-notation) is decided from those source digits
   **before rounding**: plain when `−7 < E ≤ 20`, E-notation otherwise.
5. The digits are cut to at most N significant digits with **round-half-up on the decimal
   digit string**: look only at digit N+1; if it is 5–9, add one to digit N with carry. The
   exact binary value plays no part. Trailing zeros are then dropped.
6. The text is emitted in the layout chosen in rule 4, even if rounding carried into a new
   leading digit. In E-notation the exponent is **not** adjusted after such a carry, giving a
   two-digit mantissa `10` (`10e-7`). In plain layout the carry just lengthens the integer part
   (`1000000000000000000000`, 22 digits, for the largest `f64` below `1e21`).
7. Plain integers have no decimal point and are zero-filled past N digits (`1234570`);
   fractions keep only their significant digits (`0.000123456`); E-notation is
   `<mantissa>e<exponent>` with lowercase `e`, a `-` only for negative exponents, no `+`, no
   leading zeros (`1e21`, `1.5e-7`, `1.79769313486232e308`).
8. A `-` precedes every negative non-zero value.
9. `Notation.decimal_point` = the text contains `.`; `Notation.scientific` = the layout is
   E-notation.

## 2. Non-finite values and zero

| Input | `write` result | Text written |
|---|---|---|
| any NaN (any sign, any payload), `+inf`, `-inf`, both types | `Err(Error::NonFinite)` | nothing (the writer receives zero calls) |
| `0.0`, `-0.0`, both types | `Ok(Notation { decimal_point: false, scientific: false })` | `0` |

Negative zero **loses its sign** (unlike `core::fmt`, which prints `-0`). Since nothing else
can round to zero (rounding keeps at least one significant digit), `0` is printed only for
the two zero bit patterns, and every negative non-zero value keeps its `-`.

## 3. Source digits: what the `dtoa` 1.x crate prints

`dtoa` (MIT OR Apache-2.0; the lab resolved **dtoa 1.0.11**, the newest 1.x on 2026-12-24) is
documented as a Rust port of Milo Yip's C++ `dtoa.h`, i.e. the Grisu2 algorithm (Loitsch,
"Printing Floating-Point Numbers Quickly and Accurately with Integers", PLDI 2010). For a
finite non-zero value its `Buffer::format_finite` (equivalently `Buffer::format`) prints:

- `-` for a negative value;
- then either a **plain** decimal that always contains a point (`123.456`, `0.000001`,
  `100000000000000000000.0`; integers get `.0`), or **E-notation** `d[.ddd]e[-]X`
  (`1e21`, `1.5e-7`);
- plain is used exactly when `−7 < E ≤ 20`, where `E` is the exponent of its leading
  significant digit (lab-checked on every non-zero finite `f32` and on 50 M random `f64`
  plus all powers of ten ±3 ulp: zero violations; see section 9);
- at most 9 significant digits for `f32` and at most 17 for `f64` (lab maxima: 9 and 17);
- for zero it prints `0.0` / `-0.0`.

The significant digits `D` and exponent `E` of that text are dtoa-short's input. They are
**not always** what a shortest-round-trip printer (Ryu, `core::fmt`'s `{}`) gives, nor always
the digits nearest the exact binary value. Examples (lab output of `dtoa::Buffer::format`):

| Value (bits) | dtoa digits | shortest (Ryu) | exact value | dtoa-short |
|---|---|---|---|---|
| `f32` `0x40000a13` | `2.0006149` | `2.000615` | 2.00061488… | `2.00061` |
| `f32` `0x27531ea7` | `2.9298749e-15` | `2.929875e-15` | 2.92987489…e-15 | `2.92987e-15` |
| `f32` `0x4c0e76c0` | `37346048.0` | `37346050.0` | 37346048 | `37346000` |
| `f32` `0x0001768a` (subnormal) | `1.34359e-40` | `1.3436e-40` | 1.34359299…e-40 | `1.34359e-40` |
| `f64` `0x3feffffffffffffb` | `0.9999999999999995` | `0.9999999999999994` | 0.99999999999999944… | `1` |
| `f64` `0x3eb0c6f7a0b5ed8b` | `9.999999999999996e-7` | `9.999999999999995e-7` | 9.99999999999999531…e-7 | `10e-7` |
| `f32` `0x3f800179` | `1.000045` | `1.000045` | 1.00004494… | `1.00005` |
| `f64` `0x4057b5b69c7701f5` | `94.83927070257035` | `94.83927070257035` | 94.8392707025703458… | `94.8392707025704` |

The last two rows show rule 5: the exact value is below the tie, but digit N+1 of the digit
string is a final 5, so it rounds up (exact rounding would give `1.00004` and
`94.8392707025703`). The `0x3feffffffffffffb` row shows a digit string that differs from the
shortest one in its last digit and so changes the rounding (shortest digits would give
`0.999999999999999`). The `f32` rows above it show dtoa printing more digits than needed. Using shortest digits
instead of dtoa's would give a different answer on about 1 in 4 900 non-zero `f32` values (867,882 of all
4,278,190,078) and about 1 in 410 random `f64` values (section 9), so an exact
replacement must reproduce dtoa 1.x's digits, for example by depending on `dtoa` 1.x (a
permissive crate) or by an implementation proven equal to it on all `f32` and on large
`f64` samples. Using the exact binary value rounded half-up would give a different answer on
about 1.5 % of `f32` values and 3 % of random `f64` values.

## 4. The layout thresholds

The layout depends only on `E` of the **source** digits:

| Type | Plain decimal | E-notation |
|---|---|---|
| `f32`, `f64` | `−7 < E ≤ 20`, i.e. magnitudes from `0.000001` up to `99999999999999999999.x` (by source digits) | `E ≤ −7` (below `0.000001`) or `E ≥ 21` (`1e21` and up) |

The thresholds are the **same for both types**. So `1e20` prints `100000000000000000000`,
`1e21` prints `1e21`, `0.000001` prints `0.000001`, `1e-7` prints `1e-7`, for `f32` and `f64`
alike.

Because `E` belongs to the source digits, a value whose binary value lies just below a power
of ten but whose dtoa digits are that power (for example `f64` `0x3eb0c6f7a0b5ed8d`, the
double nearest `1e-6`, whose exact value is 9.99999999999999954…e-7) takes the layout of the
power (`0.000001`, plain). A value whose source digits are all nines (`9.999999999999996e-7`)
takes the layout of the smaller exponent and, if rounding carries, prints `10e-7`.

## 5. The algorithm (verified, section 9)

Input: a finite value `x` of type `f32` (N = 6) or `f64` (N = 15).

1. **Zero.** If `x` is `+0.0` or `−0.0`: write `0`, return `Notation { decimal_point: false, scientific: false }`.
2. **Source text.** Let `S` be the text `dtoa` 1.x prints for `x` in its own type
   (section 3). Record `neg` = (`S` starts with `-`).
3. **Parse.** From `S` take the significant digits `D` (leading zeros and trailing zeros
   removed, the point removed) and the leading-digit exponent `E0`. Record the layout
   `L` = E-notation if `S` contains `e`, otherwise plain. (Equivalently `L` = plain iff
   `−7 < E0 ≤ 20`.) Let `P0 = E0 + 1` and `P = P0`.
4. **Round.** If `D` has more than N digits:
   1. let `r` be digit N+1 of `D`; keep only the first N digits;
   2. if `r ≥ 5`, add one to the last kept digit, propagating carries leftwards (9 -> 0, carry);
   3. if the carry runs off the first digit (all N digits were 9), set `D = "1"` and `P = P + 1`.
   No other digit than digit N+1 is consulted (a trailing `5` alone rounds up; there is no
   ties-to-even and no look at the exact binary value). Rounding is on the magnitude, so a
   negative value rounds away from zero exactly as its positive counterpart.
5. **Trim.** Remove trailing zeros from `D` (it keeps at least one digit). Let `k` = number of digits of `D`.
6. **Emit.** Write `-` if `neg`. Then:
   - **Plain layout** (`L` = plain), using the possibly incremented `P`:
     - `P ≤ 0`: `0.` then `−P` zeros then `D` (e.g. `0.000123456`);
     - `0 < P < k`: the first `P` digits, `.`, the remaining digits (e.g. `123.456`);
     - `P ≥ k`: `D` followed by `P − k` zeros, **no point** (e.g. `1234570`, `100`,
       `1000000000000000000000`).
   - **E-notation** (`L` = E-notation): the mantissa has `P − P0 + 1` integer digits (1
     normally, 2 after a carry out of the first digit):
     - normally: `d1`, then if `k > 1`, `.` and `d2…dk`;
     - after such a carry: `10` (no point);
     - then `e`, then the decimal integer **`E0`** (the exponent from step 3, not adjusted
       for the carry), with `-` if negative, no `+`, no leading zeros.
7. **Return** `Notation { decimal_point: <a '.' was written>, scientific: <L is E-notation> }`.

All of this is written with one `write_str` call (see `01-api.md`).

## 6. Which `Notation` comes back

| Text shape | `decimal_point` | `scientific` | Examples |
|---|---|---|---|
| zero, or plain integer (`P ≥ k`) | false | false | `0`, `1`, `-1`, `100000`, `1234570`, `1000000000000000000000` |
| plain with a fraction | true | false | `0.5`, `-123.456`, `0.000001`, `12345.7` |
| E-notation, one mantissa digit | false | true | `1e21`, `-1e-7`, `5e-324`, `1e-45` |
| E-notation after a carry | false | true | `10e-7`, `-10e-7`, `10e-304` |
| E-notation, mantissa with fraction | true | true | `1.5e-7`, `1.79769313486232e308`, `3.40282e38` |

Note that rounding can remove the point: `0.9999995_f32` (source digits `0.9999995`)
prints `1` with `decimal_point: false`; `9.999999999999999e20_f64` keeps the plain layout
and prints 22 digits.

## 7. Precision and rounding, worked

| Input | Source digits | Cut to N | Output |
|---|---|---|---|
| `f64` `0.1 + 0.2` | `0.30000000000000004` | `0.300000000000000` -> trim | `0.3` |
| `f64` `2.0/3.0` | `0.6666666666666666` | digit 16 is 6 -> up | `0.666666666666667` |
| `f64` `1234567890123456.0` | `1234567890123456.0` | digit 16 is 6 -> up, zero-fill | `1234567890123460` |
| `f64` `1.4142135623730951` | `1.4142135623730951` | `1.41421356237310` -> trim | `1.4142135623731` |
| `f64` `999999999999999.6` | `999999999999999.6` | carry out of all 15 nines | `1000000000000000` (plain) |
| `f64` `9.999999999999999e20` | `999999999999999900000.0` (E0 = 20, plain) | carry | `1000000000000000000000` |
| `f64` `9.999999999999995e-7` | `9.999999999999996e-7` (E0 = −7, E-notation) | carry | `10e-7` |
| `f32` `1234567.0` | `1234567.0` | digit 7 is 7 -> up, zero-fill | `1234570` |
| `f32` `1234565.0` | `1234565.0` | digit 7 is 5 -> up | `1234570` |
| `f32` `0x40000015` | `2.000005` | digit 7 is 5, digit 6 even -> still up | `2.00001` |
| `f32` `999999.5` | `999999.5` | carry | `1000000` |
| `f32` `9.999999e-7` | `9.999999e-7` | carry, E-notation | `10e-7` |
| `f32` `16777216.0` | `16777216.0` | digit 7 is 1 | `16777200` |
| `f32` `f32::MAX` | `3.4028235e38` | digit 7 is 3 | `3.40282e38` |

## 8. `write_unchecked` on NaN and infinity

Documented as "a well-formatted but unspecified numerical value". Observed: the output is
exactly what steps 2–7 of section 5 give when step 2 uses the text that `dtoa` 1.x
`Buffer::format_finite` prints for the same non-finite bit pattern (that function does not
check for NaN/infinity). This holds for **every** non-finite `f32` pattern and for 2.27 M
non-finite `f64` patterns (section 9). Representative results:

| Input (bits) | Text | `Notation` |
|---|---|---|
| `f64::NAN` `0x7ff8000000000000` | `2.69653970229347e308` | true, true |
| `-f64::NAN` `0xfff8000000000000` | `2.69653970229347e308` (no `-`) | true, true |
| `f64::INFINITY` `0x7ff0000000000000` | `1.79769313486232e308` | true, true |
| `f64::NEG_INFINITY` `0xfff0000000000000` | `-1.79769313486232e308` | true, true |
| `f64` `0x7ff0000000000001` | `1.79769313486232e308` | true, true |
| `f64` `0x7fffffffffffffff` | `3.59538626972463e308` | true, true |
| `f32::NAN` `0x7fc00000` | `5.10424e38` | true, true |
| `-f32::NAN` `0xffc00000` | `5.10424e38` (no `-`) | true, true |
| `f32::INFINITY` `0x7f800000` | `3.40282e38` | true, true |
| `f32::NEG_INFINITY` `0xff800000` | `-3.40282e38` | true, true |
| `f32` `0x7f800001` | `3.40282e38` | true, true |
| `f32` `0x7fffffff` | `6.80565e38` | true, true |

The magnitudes are those of the bit pattern read as if the all-ones exponent field were an
ordinary exponent (infinity reads as 2^1024 or 2^128). A replacement satisfies the contract
with any well-formed number; matching this table is needed only for byte-for-byte equality
with 0.4.0 `write_unchecked` and with 0.3.5 `write` (which behaves the same, section 9).

## 9. Verification

The model is the algorithm of section 5, written by the spec author, taking step 2's text
from `dtoa` 1.0.11 `Buffer::format_finite`. It was compared with dtoa-short 0.4.0 (release
profile, 4 threads, rustc 1.100.1, aarch64-apple-darwin). For finite inputs the crate was
called through `dtoa_short::write`; for non-finite inputs `write` was checked to return
`Err(NonFinite)` with nothing written, and `Floating::write_unchecked` was compared with the
model. "Half-even would differ" counts inputs where the same model with ties-to-even (on a
trailing `5` at digit N+1) gives a different text: evidence that the rule is half-up.

| Set | Checked | Text mismatches | `Notation` mismatches | Non-finite among them (all refused correctly) | Half-even would differ |
|---|---|---|---|---|---|
| `f32`, **every bit pattern** 0x00000000–0xffffffff | 4,294,967,296 | **0** | **0** | 16,777,216 | 68,253,286 |
| `f64` powers of ten `1e-330`…`1e310` (those that are finite and non-zero), each ±0…3 ulp, both signs | 8,846 | **0** | **0** | 0 | 0 |
| `f64` random decimal strings of exactly 15, 16 and 17 significant digits (1 M each over exponents −340…308, 1 M each over −9…23) | 6,000,000 | **0** | **0** | 4,234 (overflowed literals) | 169,029 |
| `f64` ties: random 15 digits followed by `5` (3 M over all exponents, 1 M over −9…23), each ±1 ulp both signs; plus `9.99999999999999{5,50000001,49999999,6,4}e<every exponent>` ±3 ulp | 23,986,748 | **0** | **0** | 17,244 | 3,520,472 |
| `f64` integers: 2^53 − k and 2^53 + 2k (k < 200 000), 10^n ± k (n ≤ 17, k < 20 000, both signs), 999 999 999 999 000 + k and + k + 0.5 (k < 2 M), 2 M random integers below 2^53 | 7,840,000 | **0** | **0** | 0 | 203,206 |
| `f64` thresholds and extremes: ±100 000 ulp around `1e21`, `1e-6`, `1e-7`, `1e20`, `1e15`, `1e16`, `1e17`, `1`, `0.1`, `MAX`, `MIN_POSITIVE`, `5e-324`, `9.999999999999999e20`, `9.999999999999999e-7` (both signs); the lowest 2 M patterns, the 2 M below `MAX`, 2 M around the normal/subnormal border, 2 M random subnormals; 2 M random NaN/infinity patterns | 15,400,030 | **0** | **0** | 2,200,000 | 267,529 |
| `f64` uniformly random 64-bit patterns (seeded, 4 × 25 M) | 100,000,000 | **0** | **0** | 48,576 | 2,727,823 |
| **`f64` total** | **153,235,624** | **0** | **0** | 2,270,054 | |

Layout description of section 3, checked on the dtoa 1.0.11 text alone: every non-zero finite
`f32` (4,278,190,078 values) and 50 M random `f64` plus all powers of ten ±3 ulp: plain form
exactly when `−7 < E ≤ 20`, plain form always contains a point, **0 violations**; largest
digit counts seen 9 (`f32`) and 17 (`f64`).

Digit-source alternatives. The rounded digit string and point position `(D, P)` after step 4,
computed from three sources, compared with the one computed from dtoa's digits (layout
ignored, so these counts measure digits only):

| Source of digits | `f32` inputs | Differ from dtoa-short | Random `f64` (50 M drawn, non-finite skipped, plus powers of ten ±3 ulp) | Differ |
|---|---|---|---|---|
| dtoa 1.0.11 (the rule) | all 4,278,190,078 non-zero finite | 0 (this is the model above) | | 0 |
| Ryu 1.0.23 shortest round-trip digits | all 4,278,190,078 | 867,882 | 50,000,000 | 121,893 |
| exact binary value, rounded half-up | 267,386,878 (every 16th pattern) | 4,027,762 | 50,000,000 | 1,477,803 |

So neither shortest digits nor exact rounding reproduce dtoa-short; dtoa's Grisu2 digits do.

Version comparison, dtoa-short 0.3.5 `write` vs 0.4.0 `write_unchecked` (text and `Notation`): all 4,294,967,296 `f32` patterns (non-finite included) and 50,000,000 random `f64` patterns, **0 differences**. For finite input 0.4.0 `write` equals `write_unchecked`, so the 0.4.0 change is confined to non-finite input.
