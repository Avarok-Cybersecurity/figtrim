# dtoa-short 0.4.0: interface contract, overview

Clean-room specification written by the spec author (the "dirty side") from public material
only: crates.io registry metadata, the README, manifest, licence and CI file at the commit
that was published as 0.4.0, the rendered rustdoc item pages (signatures, trait-impl lists,
doc prose), one pull-request discussion, and black-box runs of the published crate in the
spec author's scratch lab. No implementation source of dtoa-short or of cssparser was opened.
All prose is the spec author's own wording. See `SOURCES.md`.

Files in this directory:

| File | Contents |
|---|---|
| `00-overview.md` | crate facts, versions, features, `no_std`, dependencies, licence |
| `01-api.md` | every public item, its signature, trait impls, derives, error and writer behaviour |
| `02-output-format.md` | **the output contract**: digit source, rounding, layout, `Notation`; the verified algorithm and its verification counts |
| `03-edge-cases.md` | 175 input -> output -> `Notation` rows generated in the lab |
| `04-test-suite.md` | where the target's own tests live and how to run them against a replacement |
| `05-dependents.md` | how cssparser depends on it (it pins `^0.3`, not 0.4) |
| `06-performance.md` | performance claims (none) and lab timings |
| `SOURCES.md` | every URL, version and lab file used |

## Crate facts

| Fact | Value |
|---|---|
| Package name | `dtoa-short` |
| Library crate name | `dtoa_short` |
| Version specified here | **0.4.0**, published 2026-12-19 (index `pubtime` 2026-12-19T02:37:32Z) |
| Index checksum (0.4.0) | `8734e50d5a9ec306710fed0e239194674b4e3dd71bff6230fa9cb0d219103fe5` |
| Previous version | 0.3.5 (2024-06-07), the version almost every user has (117.8 M downloads of 0.3.5 vs 206 of 0.4.0 on 2026-12-24) |
| Registry description | "Serialize float number and truncate to certain precision" |
| Keywords / categories | `float` / `value-formatting` |
| Author | Xidorn Quan |
| Repository | github.com/upsuper/dtoa-short. **There are no git tags.** The commit published as 0.4.0 is `5aef6b4533b61bb662f9b09bf6afd1da219da7d4` (committed 2026-12-19T02:37:16Z, 16 s before the crate's publish time; its manifest says `version = "0.4.0"`; the maintainer's PR comment says the change "has been published as 0.4.0"). |
| Licence field | `MPL-2.0` (every version 0.1–0.4.0) |
| Licence file | `LICENSE` at the repository root, the unmodified Mozilla Public License Version 2.0 text (373 lines, 16725 bytes). SPDX: `MPL-2.0`. The manifest's `include` list ships it in the crate. |
| Edition | none declared in the manifest, so **edition 2015** |
| `rust-version` (MSRV) | **not declared**. The only dependency, `dtoa` 1.x, declares `rust-version = 1.68` in its latest release (1.0.11), so a fresh resolve needs Rust 1.68 or newer. The lab used rustc 1.100.1. |
| Cargo features | **none** (the index `features` map is empty; no `std` feature) |
| `no_std` | **yes, unconditionally.** A crate marked `#![no_std]` that calls `dtoa_short::write` builds for `thumbv7em-none-eabi` (a bare-metal target with no `std`) with no features and no allocator. The public API needs no allocation: it writes into any `core::fmt::Write`. (0.3.5 introduced `no_std`; its commit title is "feat: no-std support".) |
| Packaged files (manifest `include`) | `src/*.rs`, `Cargo.toml`, `LICENSE` (tests and README are not in the crate) |
| CI | `.travis.yml`: language rust; toolchains stable, beta, nightly (nightly allowed to fail); `cache: cargo`. No GitHub Actions workflow exists. README badges point at Travis and Codecov. |

## Dependencies (from the sparse index and manifest)

| Name | Requirement | Kind | Notes |
|---|---|---|---|
| `dtoa` | `^1` (manifest `dtoa = "1"`) | normal | Grisu2 float printer, licence **MIT OR Apache-2.0** (permissive). Resolved in the lab to **dtoa 1.0.11**. dtoa-short's `Floating` trait has `dtoa::Float` as its supertrait (see `01-api.md`). |
| `float-cmp` | `^0.4` | dev | used only by the test file (see `04-test-suite.md`) |

No optional dependencies, no build script, no proc macros.

## What the crate does

It prints an `f32` or `f64` in decimal with **reduced precision**: at most **6 significant
digits for `f32`** and **15 for `f64`** (confirmed exhaustively for `f32`, and on more than
153 million `f64` inputs; see `02-output-format.md`). The precision matches what CSS
serialisation wants (it is used by cssparser, i.e. Servo and Firefox's style system): short,
stable text that hides binary noise, so `0.1 + 0.2` prints `0.3` and `1.0/3.0` as `f32` prints
`0.333333`.

Shape of the output, in brief (exact rules in `02-output-format.md`):

- Plain decimal (`123.456`, `0.000001`, `100000000000000000000`) or E-notation (`1e21`,
  `1.5e-7`), chosen by the decimal exponent; lowercase `e`, no `+`, no leading zeros in the
  exponent.
- Integers print without a decimal point (`1`, `100`); trailing zeros after the point are
  trimmed; zero and negative zero both print `0`.
- The digits that get rounded are those the `dtoa` 1.x crate prints (Grisu2), which are not
  always the shortest round-trip digits; rounding is half-up on that digit string.
- The function returns a `Notation { decimal_point, scientific }` describing the text it wrote.
- Since 0.4.0, NaN and infinities are refused with `Error::NonFinite` and nothing is written;
  `write_unchecked` keeps the 0.3 behaviour of printing a finite-looking number for them.

## Version history relevant to a replacement

| Version | Change visible in the public API or behaviour |
|---|---|
| 0.3.5 | `pub type DtoaResult = Result<Notation, core::fmt::Error>`; `trait Floating: dtoa::Float { fn write<W: Write>(self, dest: &mut W) -> DtoaResult; }`; `fn write`. Non-finite inputs print a finite-looking number and return `Ok`. |
| **0.4.0** | New `pub enum Error { NonFinite, Format(core::fmt::Error) }`; `DtoaResult` becomes `Result<Notation, Error>`; `Floating::write` (and `write`) return `Err(Error::NonFinite)` for NaN/infinity without writing; new required method `Floating::write_unchecked` returning `Result<Notation, core::fmt::Error>` with the old behaviour. Commit title: "Check whether the value is finite in `write` method". |

For every finite input the text and `Notation` of 0.4.0 equal those of 0.3.5 (lab: all 2^32
`f32` patterns and 50 M random `f64`; `write_unchecked` of 0.4.0 also equals 0.3.5 `write` for
non-finite inputs). Counts are in `02-output-format.md`.
