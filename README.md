<div align="center">

<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/mark-ondark.svg"> <img src="assets/mark.svg"
alt="figtrim" height="72">
</picture>

# figtrim

**A drop-in replacement for dtoa-short: short float formatting for Rust, byte for byte the same text.**

Formats `f32` with 6 significant digits and `f64` with 15, the way style engines serialise numbers, with output
identical to the dtoa-short crate on every one of the 4,294,967,296 `f32` values and on every `f64` tested.
dtoa-short's own tests pass unmodified. MIT OR Apache-2.0, no `unsafe`, `no_std`, no dependencies.

[![crates.io](https://img.shields.io/crates/v/figtrim?style=flat-square&color=4338ca)](https://crates.io/crates/figtrim)
[![docs.rs](https://img.shields.io/docsrs/figtrim?style=flat-square)](https://docs.rs/figtrim)
[![CI](https://img.shields.io/github/actions/workflow/status/Avarok-Cybersecurity/figtrim/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/Avarok-Cybersecurity/figtrim/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.65-a16207?style=flat-square)](#compatibility)
[![every f32 identical](https://img.shields.io/badge/every%20f32-identical%20to%20dtoa--short-4338ca?style=flat-square)](docs/design/04-proof.md)
[![drop-in](https://img.shields.io/badge/dtoa--short%200.4-suite%20passing-4338ca?style=flat-square)](docs/COMPAT.md)
[![speed](https://img.shields.io/badge/random%20f32-2.13%C3%97%20faster%20than%20dtoa--short-a16207?style=flat-square)](#benchmarks)

[Quick start](#quick-start) · [Migrating from dtoa-short](#migrating-from-dtoa-short) · [Benchmarks](#benchmarks) ·
[Limits](#what-this-does-not-prove) · [FAQ](#questions-people-ask) · Website: [figtrim.avarok.net](https://figtrim.avarok.net)

</div>

---

**Status.** Version 0.1.0.

**What it is.** figtrim writes a float as short decimal text: at most 6 significant digits for `f32` and 15 for
`f64`, plain notation from `1e-6` up to `1e21` and E-notation outside it, no trailing zeros, `-0.0` as `0`. It
reports whether the text has a decimal point and whether it is in E-notation, so a CSS serialiser can tell
`12` from `12.5` without parsing. It is a drop-in replacement for the [dtoa-short](https://crates.io/crates/dtoa-short)
crate: the 0.4.0 API at the crate root and the 0.3.5 API, which `cssparser` uses, in `figtrim::v0_3`.

**Why it exists.** Style engines serialise every length, percentage, angle and colour channel through this
function. dtoa-short prints the shortest representation first and then rounds the printed text. figtrim generates
the same Grisu2 digits only as far as the rounding can see, rounds them as an integer and lays out the text in one
pass, so it does about half the work.

**How fast.** <!-- headline:start -->2.13× faster than dtoa-short 0.4.0 on random f32 values (40.5 ns against 86.4 ns per value, single thread)<!-- headline:end -->. The full tables, including the workloads where it gains
less, are under [Benchmarks](#benchmarks).

## Quick start

```toml
[dependencies]
figtrim = "=0.1.0"
```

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

This is [`examples/quick_start.rs`](examples/quick_start.rs), which CI runs. `write` takes any `core::fmt::Write`,
appends, and calls it exactly once per number.

## Migrating from dtoa-short

From dtoa-short 0.4, one line in Cargo.toml and no source change:

```diff
 [dependencies]
- dtoa-short = "0.4"
+ dtoa-short = { package = "figtrim", version = "=0.1.0" }
```

The pin is exact, so no later version reaches you before you choose it.

From dtoa-short 0.3, point the same name at the 0.3 interface:

```rust
use figtrim::v0_3 as dtoa_short; // write() formats NaN and infinities, as 0.3.5 does
```

Every public item of dtoa-short 0.4.0 and 0.3.5 has a row in [docs/COMPAT.md](docs/COMPAT.md). The differences a
caller can notice:

| | dtoa-short 0.4.0 | figtrim |
|---|---|---|
| `Floating`'s supertrait | `dtoa::Float` | a private sealing trait (no dependencies); calling the methods and naming `Floating` in bounds work unchanged |
| [dependencies](docs/DEPENDENCIES.md), all levels | 1 (`dtoa`) | 0 |
| minimum Rust | not declared (1.68 through `dtoa` 1.0.11) | 1.65 |
| text, `Notation`, errors, writer calls | | identical |

## Benchmarks

figtrim against dtoa-short 0.4.0 and 0.3.5 (the crates it replaces; same output), and, as reference points with
different output, dtoa 1.0.11 (the Grisu2 printer dtoa-short is built on), ryu 1.0.23 and the standard library's
`Display` (both shortest round-trip). "copy only" is the time to copy figtrim's finished text into the output
`String`: the share of every contender's time that no formatter can remove. Workloads: `random-bits` (2,000,000
random bit patterns), `css-integers` (every whole number from -100,000 to 100,000), `css-k/10` and `css-k/100`
(k/10 and k/100 for the same k: one and two decimals), `css-k/3` and `css-k/7` (values that need every digit and
are rounded). Method: [docs/design/05-bench.md](docs/design/05-bench.md). Reproduce:
`node scripts/bench/drive.mjs --max-load 8`.

<!-- bench:start (generated by scripts/bench-charts.mjs; do not edit) -->
Machine: Apple M3 Max, 16 cores, 64 GB, Darwin 27.2.0 arm64, rustc 1.100.1 (20ddd0171 2026-11-25). One-minute load average during the runs: 9.11 to 11.2. Each cell is the median of 5 fresh processes; each process reports the median of 5 timed passes over the whole workload after a warm-up. "÷ figtrim" is the other crate's time divided by figtrim's (above 1× means figtrim is faster). Raw data: [`bench/results/2026-12-24-apple-m3-max.jsonl`](bench/results/2026-12-24-apple-m3-max.jsonl).

### f32 (6 significant digits)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-f32-dark.svg">
  <img src="assets/bench-f32.svg" alt="f32 (6 significant digits): ns per value for each workload, as in the table below" width="100%">
</picture>

| workload | values | figtrim 0.1.0 | dtoa-short 0.4.0 | ÷ figtrim | dtoa-short 0.3.5 | ÷ figtrim | dtoa 1.0.11 (Grisu2) | ryu 1.0.23 (shortest) | std Display (shortest) | copy only (floor) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| random-bits | 2,000,000 | 40.5 ns | 86.4 ns | 2.13× | 85.9 ns | 2.12× | 67.3 ns | 29.4 ns | 75.5 ns | 8.20 ns |
| css-integers | 200,001 | 11.5 ns | 31.5 ns | 2.75× | 30.6 ns | 2.67× | 20.1 ns | 15.6 ns | 28.1 ns | 3.82 ns |
| css-k/10 | 200,001 | 25.3 ns | 39.3 ns | 1.55× | 38.2 ns | 1.51× | 28.3 ns | 17.4 ns | 40.3 ns | 4.18 ns |
| css-k/100 | 200,001 | 22.4 ns | 42.3 ns | 1.89× | 41.8 ns | 1.87× | 30.1 ns | 17.5 ns | 43.4 ns | 4.26 ns |
| css-k/3 | 200,001 | 13.8 ns | 40.9 ns | 2.98× | 40.0 ns | 2.90× | 28.6 ns | 13.6 ns | 34.1 ns | 3.77 ns |
| css-k/7 | 200,001 | 16.3 ns | 45.3 ns | 2.78× | 43.6 ns | 2.68× | 32.4 ns | 13.8 ns | 43.2 ns | 3.44 ns |

### f64 (15 significant digits)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-f64-dark.svg">
  <img src="assets/bench-f64.svg" alt="f64 (15 significant digits): ns per value for each workload, as in the table below" width="100%">
</picture>

| workload | values | figtrim 0.1.0 | dtoa-short 0.4.0 | ÷ figtrim | dtoa-short 0.3.5 | ÷ figtrim | dtoa 1.0.11 (Grisu2) | ryu 1.0.23 (shortest) | std Display (shortest) | copy only (floor) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| random-bits | 2,000,000 | 47.9 ns | 102 ns | 2.12× | 101 ns | 2.10× | 76.4 ns | 32.5 ns | 100 ns | 7.89 ns |
| css-integers | 200,001 | 11.1 ns | 32.8 ns | 2.97× | 32.1 ns | 2.90× | 22.1 ns | 30.6 ns | 27.6 ns | 3.90 ns |
| css-k/10 | 200,001 | 24.3 ns | 41.9 ns | 1.72× | 40.9 ns | 1.68× | 29.8 ns | 27.8 ns | 40.1 ns | 4.12 ns |
| css-k/100 | 200,001 | 21.9 ns | 44.2 ns | 2.02× | 43.1 ns | 1.97× | 31.4 ns | 26.4 ns | 43.3 ns | 4.14 ns |
| css-k/3 | 200,001 | 17.2 ns | 51.5 ns | 3.00× | 50.6 ns | 2.95× | 36.3 ns | 21.3 ns | 39.0 ns | 3.88 ns |
| css-k/7 | 200,001 | 20.6 ns | 57.2 ns | 2.77× | 55.8 ns | 2.70× | 39.6 ns | 18.1 ns | 45.1 ns | 3.48 ns |
<!-- bench:end -->

### How it compares

| | figtrim 0.1.0 | dtoa-short 0.4.0 | dtoa-short 0.3.5 | ryu 1.0.23 |
|---|---|---|---|---|
| output | 6 / 15 significant digits | the same | the same | shortest round trip |
| reports point and notation | yes | yes | yes | no |
| NaN and infinity | error (`v0_3`: formatted) | error | formatted | caller's job (`format_finite`) |
| [dependencies](docs/DEPENDENCIES.md), all levels | 0 | 1 | 1 | 0 |
| `unsafe` in the crate | none (`forbid`) | not stated | not stated | yes |
| licence | MIT OR Apache-2.0 | MPL-2.0 | MPL-2.0 | Apache-2.0 OR BSL-1.0 |

## What this does not prove

- **Values with one or two decimals gain least.** On `css-k/10` figtrim is 1.55× (`f32`) and 1.72× (`f64`) faster than
  dtoa-short 0.4.0, and on `f32` `css-k/100` 1.89×: Grisu2 stops early on these values, so there is less work to
  skip. The 2× and higher figures are for random values, whole numbers and values that need every digit.
- **ryu is faster, with different output.** ryu 1.0.23 prints the shortest round-trip text, not 6 or 15 significant
  digits, and it is faster than figtrim on random values (29.4 against 40.5 ns for `f32`, 32.5 against 47.9 ns for
  `f64`) and on one- and two-decimal values. figtrim is faster on whole numbers and on `f64` k/3. Neither replaces
  the other.
- **One machine, under load.** Every number comes from one Apple M3 Max that was running other work (one-minute load
  9 to 11 on 16 cores). Ratios come from the same processes and move less than the absolute times; another CPU
  will move both.
- **`f64` is checked, not exhausted.** Every `f32` is compared with dtoa-short; for `f64` the evidence is 200 million
  random values, about 7 million targeted ones and the property tests (docs/design/04-proof.md).
- **cssparser needs a one-line fork.** cssparser 0.38 depends on `dtoa-short = "0.3"`, and Cargo cannot patch a
  crate with a differently named one, so using figtrim under cssparser means renaming that dependency in a fork or
  vendored copy.

## Compatibility

- Rust 1.65 or newer; `no_std` with no allocation and no dependencies. Builds for `wasm32-unknown-unknown` and
  `thumbv7em-none-eabi` in CI.
- `f32` and `f64` only, as dtoa-short.
- Item by item: [docs/COMPAT.md](docs/COMPAT.md). How identical output is checked: [docs/design/04-proof.md](docs/design/04-proof.md).

## How it works

- **Digits**: Grisu2 (Loitsch, 2010), the algorithm the `dtoa` crate implements, generated only up to digit 7
  (`f32`) or 16 (`f64`). The integer part is one division when no stop can occur in it, and the fraction's stop is
  found with one multiply-and-compare per position in a double-width word, so no digit is extracted one at a time.
- **Rounding**: half-up on that digit, as an integer, with the carry and the trailing zeros handled in place. The
  layout is chosen before rounding, which reproduces dtoa-short's `10e-7` and its 22-digit `1e21`.
- **Text**: written right to left two digits at a time into a stack buffer that starts filled with `'0'`, then
  handed to the writer in one call. Whole numbers below 10^6 (`f32`) or 10^15 (`f64`) skip Grisu2.

Design notes: [docs/DESIGN.md](docs/DESIGN.md).

## Questions people ask

**Is figtrim a drop-in replacement for dtoa-short?** Yes: rename the dependency (above). The text and the
`Notation` are identical to dtoa-short 0.4.0 and 0.3.5 on all 4,294,967,296 `f32` values and on every `f64` in a
210-million-value test set, checked in CI on every change, and dtoa-short's own tests pass unmodified.

**How do I format a float to 6 significant digits in Rust without trailing zeros?** `figtrim::write(&mut s, x)` with
an `f32` gives at most 6 significant digits (`100.0f32 / 3.0` is `33.3333`, `1.5f32` is `1.5`, `1e-9f32` is `1e-9`);
an `f64` gives 15. `format!("{:.6}")` fixes the digits after the point instead, and keeps trailing zeros.

**Does it print the same digits as ryu or `format!("{}")`?** No, and neither does dtoa-short: both crates round to
6 or 15 significant digits, so `0.1 + 0.2` is `0.3` here and `0.30000000000000004` from ryu and `format!("{}")`.

**Can I use it in a commercial or closed-source project?** Yes: figtrim is licensed MIT OR Apache-2.0 at your
option and has no dependencies, so nothing places obligations on your own code.

**Can cssparser use it?** cssparser 0.38 depends on `dtoa-short = "0.3"`. A `[patch.crates-io]` entry cannot rename
a crate, so the swap is made in a fork or a vendored copy of cssparser by renaming that dependency to figtrim and
importing `figtrim::v0_3`; the API it calls is identical.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) (clean-room rules apply) and [SECURITY.md](SECURITY.md) for private reports.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in figtrim by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. See
[NOTICE](NOTICE) for how it was written.

---
<!-- more-software:begin -->Enjoy superior, free, open-source, non-GPL licensed software? Consider following Thomas Braun
([GitHub](https://github.com/tbraun96) ◆ [thomaspbraun.com](https://thomaspbraun.com) ◆ [LinkedIn](https://linkedin.com/in/tpbraun) ◆ [Medium Blog](https://blog.thomaspbraun.com/)).
Here's a list of more software: [leafmark](https://leafmark.avarok.net) (PDF to Markdown) ◆ [scribal](https://scribal.avarok.net) (HTML to Markdown) ◆ [perennial](https://perennial.avarok.net) (persistent collections) ◆ [tinto](https://tinto.avarok.net) (terminal colours) ◆ [heic-rs](https://heic-rs.avarok.net) (HEIC codec) ◆ [heapdex](https://heapdex.avarok.net) (indexed priority queue) ◆ [glance](https://glance.avarok.net/) (accessibility checker) ◆ [swath](https://swath.avarok.net) (image processing) ◆ [contourist](https://contourist.avarok.net) (bitmap to SVG tracing) ◆ [hueline](https://hueline.avarok.net) (ANSI to HTML) ◆ [spanwise](https://spanwise.avarok.net) (intervals for Python) ◆ [vtgrid](https://vtgrid.avarok.net) (terminal screen for Python) ◆ [geocrumb](https://geocrumb.avarok.net) (geohashes for Python) ◆ [flintstack](https://flintstack.avarok.net) (flame graphs) ◆ [leaptick](https://leaptick.avarok.net) (time scales and epochs) ◆ [atlas](https://atlasinference.io) (LLM inference engine) ◆ [dgx-vllm](https://github.com/Avarok-Cybersecurity/dgx-vllm) (vLLM for DGX) ◆ [Citadel Workspace](https://work.avarok.net) (post-quantum workspace) ◆ [Citadel Protocol SDK](https://avarok.net) (post-quantum encryption SDK) ◆ [vortex](https://vortex.avarok.net) (worker pool) ◆ [zstd-rs](https://zstd-rs.avarok.net) (Zstandard codec) ◆ [rsadb](https://rsadb.avarok.net) (Android Debug Bridge client) ◆ [lattice-db](https://avarok-cybersecurity.github.io/lattice-db/) (graph and vector database) ◆ [rillz](https://github.com/Avarok-Cybersecurity/rillz) (small-frame lossless codec) ◆ [geoharness](https://geo.avarok.net) (site build and deploy) ◆ [ccox](https://github.com/Avarok-Cybersecurity/ccox) (code compliance checks) ◆ [atsgate](https://ats.express) (resume scorer)<!-- more-software:end -->
