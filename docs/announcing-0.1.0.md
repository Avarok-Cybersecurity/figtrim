# Announcing figtrim 0.1.0: a drop-in replacement for dtoa-short, 2.13× faster on random f32 values

figtrim 0.1.0 is a drop-in replacement for the Rust dtoa-short crate that prints the same text on every one of the 4,294,967,296 `f32` values and is 2.13× faster than dtoa-short 0.4.0 on random `f32` values (40.5 ns against 86.4 ns per value, single thread, Apple M3 Max).

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the Citadel Protocol. Published 2026-12-24.

figtrim formats a float as short decimal text: at most 6 significant digits for `f32` and 15 for
`f64`, the way style engines serialise numbers. Its output is identical to
[dtoa-short](https://crates.io/crates/dtoa-short)'s on all `f32` values and on every `f64` in a
210-million-value test set, and dtoa-short's own tests pass unmodified against it. Add it with
`figtrim = "=0.1.0"` ([crates.io](https://crates.io/crates/figtrim), [docs.rs](https://docs.rs/figtrim));
it needs Rust 1.65 or newer, is `no_std` with no allocation and no dependencies, contains no
`unsafe` code and is licensed MIT OR Apache-2.0.

## What is figtrim?

figtrim writes `f32` with at most 6 significant digits and `f64` with 15: plain notation from `1e-6`
up to `1e21` and E-notation outside it, no trailing zeros, and `-0.0` as `0`. It also reports
whether the text has a decimal point and whether it is in E-notation, so a CSS serialiser can tell
`12` from `12.5` without parsing. Style engines serialise every length, percentage, angle and colour
channel through this function.

figtrim is an independent implementation of the public interface of dtoa-short, the crate written
by Xidorn Quan. It provides dtoa-short 0.4.0's API at
the crate root and the 0.3.5 API, which cssparser uses, in `figtrim::v0_3`. figtrim owes that
interface, its output format and the test suite it is checked against to dtoa-short and its author.

```rust
use figtrim::{Error, Notation};

let mut css = String::new();

let n = figtrim::write(&mut css, 0.1 + 0.2)?; // f64: 15 significant digits
assert_eq!(n, Notation { decimal_point: true, scientific: false });
css.push_str("px ");

figtrim::write(&mut css, 100.0f32 / 3.0)?; // f32: 6 significant digits
css.push_str("% ");

let n = figtrim::write(&mut css, 1.5e-9)?;
assert!(n.scientific);

assert_eq!(css, "0.3px 33.3333% 1.5e-9");
assert!(matches!(figtrim::write(&mut css, f32::NAN), Err(Error::NonFinite)));
```

`write` takes any `core::fmt::Write`, appends to it, and calls it exactly once per number.

## How do I switch from dtoa-short to figtrim?

From dtoa-short 0.4, change one line in Cargo.toml. No source change is needed:

```diff
 [dependencies]
- dtoa-short = "0.4"
+ dtoa-short = { package = "figtrim", version = "=0.1.0" }
```

From dtoa-short 0.3, point the same name at the 0.3 interface:

```rust
use figtrim::v0_3 as dtoa_short; // write() formats NaN and infinities, as 0.3.5 does
```

The text, the `Notation`, the errors and the calls made on the writer are identical. The
differences a caller can notice: `Floating`'s supertrait is a private sealing trait instead of
`dtoa::Float` (calling its methods and naming `Floating` in bounds work unchanged), figtrim has no
dependencies where dtoa-short depends on `dtoa` 1.x, and figtrim declares Rust 1.65 as its minimum.
Every public item of dtoa-short 0.4.0 and 0.3.5 has a row in
[the compatibility notes](https://figtrim.avarok.net/docs/compat/).

cssparser 0.38 depends on `dtoa-short = "0.3"`, and a `[patch.crates-io]` entry cannot rename a
crate, so using figtrim under cssparser means renaming that dependency in a fork or a vendored copy
of cssparser and importing `figtrim::v0_3`.

## How much faster is figtrim than dtoa-short?

2.13× on random `f32` values and 2.12× on random `f64` values. Across the six workloads the gain over
dtoa-short 0.4.0 runs from 1.55× (`f32` values with one decimal) to 3.00× (`f64` values that need
every digit). Against dtoa-short 0.3.5, the version cssparser depends on, figtrim is 2.12× faster on
random `f32` values and 2.10× on random `f64` values.

| `f32`, 6 significant digits | values | figtrim 0.1.0 | dtoa-short 0.4.0 | dtoa-short ÷ figtrim |
|---|---:|---:|---:|---:|
| random bit patterns | 2,000,000 | 40.5 ns | 86.4 ns | 2.13× |
| whole numbers, -100,000 to 100,000 | 200,001 | 11.5 ns | 31.5 ns | 2.75× |
| k/10 (one decimal) | 200,001 | 25.3 ns | 39.3 ns | 1.55× |
| k/100 (two decimals) | 200,001 | 22.4 ns | 42.3 ns | 1.89× |
| k/3 (every digit, rounded) | 200,001 | 13.8 ns | 40.9 ns | 2.98× |
| k/7 (every digit, rounded) | 200,001 | 16.3 ns | 45.3 ns | 2.78× |

| `f64`, 15 significant digits | values | figtrim 0.1.0 | dtoa-short 0.4.0 | dtoa-short ÷ figtrim |
|---|---:|---:|---:|---:|
| random bit patterns | 2,000,000 | 47.9 ns | 102 ns | 2.12× |
| whole numbers, -100,000 to 100,000 | 200,001 | 11.1 ns | 32.8 ns | 2.97× |
| k/10 (one decimal) | 200,001 | 24.3 ns | 41.9 ns | 1.72× |
| k/100 (two decimals) | 200,001 | 21.9 ns | 44.2 ns | 2.02× |
| k/3 (every digit, rounded) | 200,001 | 17.2 ns | 51.5 ns | 3.00× |
| k/7 (every digit, rounded) | 200,001 | 20.6 ns | 57.2 ns | 2.77× |

Time per value; a ratio above 1× means figtrim is faster. The full tables, with dtoa-short 0.3.5,
dtoa 1.0.11, ryu 1.0.23, the standard library's `Display` and the cost of copying the finished text
into the output, are on [the project site](https://figtrim.avarok.net/#benchmarks).

## Why is it faster?

dtoa-short prints the shortest representation of the number first and then rounds the printed text.
figtrim generates the same Grisu2 digits only as far as the rounding can see, rounds them as an
integer and lays out the text in one pass, so it does about half the work.

- **Digits.** Grisu2 (Loitsch, 2010), the algorithm the `dtoa` crate implements, generated only up
  to digit 7 (`f32`) or 16 (`f64`). The integer part is one division when no stop can occur in it,
  and the fraction's stop is found with one multiply-and-compare per position in a double-width
  word, so no digit is extracted one at a time.
- **Rounding.** Half-up on that digit, as an integer, with the carry and the trailing zeros handled
  in place. The layout is chosen before rounding, which reproduces dtoa-short's `10e-7` and its
  22-digit `1e21`.
- **Text.** Written right to left two digits at a time into a stack buffer that starts filled with
  `'0'`, then handed to the writer in one call. Whole numbers below 10^6 (`f32`) or 10^15 (`f64`)
  skip Grisu2.

The design is written up in [the design notes](https://figtrim.avarok.net/docs/design/).

## How was it measured?

Everything ran on one machine: an Apple M3 Max (16 cores, 64 GB), Darwin 27.2.0 arm64, with rustc
1.100.1, on a single thread. The machine was running other work: its one-minute load average was
9.11 to 11.2 during the runs. Each value is formatted into a reused `String` that is cleared first.
The workloads are 2,000,000 random bit patterns, every whole number from -100,000 to 100,000, and
k/10, k/100, k/3 and k/7 for the same k.

Each cell is the median of 5 fresh processes, and each process reports the median of 5 timed passes
over the whole workload after a warm-up. A ratio is dtoa-short's time divided by figtrim's, measured
in the same processes. The benchmark crate pins every contender's version, and the raw data is one
JSON line per measurement in
[`bench/results/2026-12-24-apple-m3-max.jsonl`](https://github.com/Avarok-Cybersecurity/figtrim/blob/HEAD/bench/results/2026-12-24-apple-m3-max.jsonl).
`node scripts/bench/drive.mjs --max-load 8` reproduces it, and the method is in
[the benchmark chapter](https://figtrim.avarok.net/docs/design/05-bench/).

## How do we know the output is identical?

Four independent checks back the claim, and each was shown to fail on broken code:

- **Every `f32`.** All 4,294,967,296 bit patterns are compared with dtoa-short 0.4.0 and 0.3.5: the
  text, the `Notation`, the `NonFinite` error with nothing written, `write_unchecked`, and the 0.3.5
  interface. CI runs the full comparison on every pull request.
- **`f64`, random and targeted.** 200 million random bit patterns locally and 50 million new ones on
  every CI run, plus about 7 million targeted values: every power of ten and its neighbours, every
  layout threshold, half-way ties at digit 16, carries, subnormals, the extremes, NaN and
  infinities.
- **Property tests** on random bits, CSS-like quotients and decimal literals, on every `cargo test`.
- **dtoa-short's own suite.** dtoa-short 0.4.0's `tests/basic.rs`, fetched at a pinned commit and
  run unmodified in CI.

As a negative control, changing the rounding from half-up to half-down makes 6 unit tests fail,
3 of the 4 property tests find a counterexample, and the differential comparison reports 100,138 mismatches in
1,000,000 random `f64` values. dtoa-short's own suite still passes on that broken build, because it
compares round trips approximately, which is why it is not the only check. The details are in
[the proof chapter](https://figtrim.avarok.net/docs/design/04-proof/).

## What do these numbers not prove?

- **Values with one or two decimals gain least.** On k/10, figtrim is 1.55× (`f32`) and 1.72×
  (`f64`) faster than dtoa-short 0.4.0, and on `f32` k/100 1.89×: Grisu2 stops early on these
  values, so there is less work to skip. The 2× and higher figures are for random values, whole
  numbers and values that need every digit.
- **ryu is faster, with different output.** ryu 1.0.23 prints the shortest round-trip text, not 6
  or 15 significant digits, and it is faster than figtrim on random values (29.4 against 40.5 ns for
  `f32`, 32.5 against 47.9 ns for `f64`) and on one- and two-decimal values. figtrim is faster on
  whole numbers and on `f64` k/3. Neither replaces the other.
- **One machine, under load.** Every number comes from one Apple M3 Max that was running other work.
  Ratios come from the same processes and move less than the absolute times; another CPU will move
  both.
- **`f64` is checked, not exhausted.** `f64` has 2^64 values; the random and targeted sets cover
  about 210 million of them, concentrated where an implementation is most likely to differ.
- **cssparser needs a one-line fork**, as described above.

## Who builds figtrim?

[figtrim](https://figtrim.avarok.net) is an open-source project of
[Avarok Cybersecurity](https://avarok.net), written by Thomas Braun. Avarok's main product is
[Citadel Workspace](https://work.avarok.net), a post-quantum, peer-to-peer collaborative workspace
built on the Citadel Protocol. figtrim owes its interface, its output format and its reference
tests to dtoa-short and its author, Xidorn Quan.

The source, issues and changelog are on
[GitHub](https://github.com/Avarok-Cybersecurity/figtrim). Release notes and benchmark updates are
posted on [X at @tbraun96](https://x.com/tbraun96).
