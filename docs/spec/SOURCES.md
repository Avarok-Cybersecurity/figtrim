# Sources and lab log

Written 2026-12-24 by the **spec author** (the dirty side of the clean room). Target:
`dtoa-short` 0.4.0 (MPL-2.0). The implementer of `figtrim` works only from this directory.

## What was read

| Source | URL / location | Used for |
|---|---|---|
| Sparse index, dtoa-short | https://index.crates.io/dt/oa/dtoa-short | versions, deps (`dtoa ^1`, dev `float-cmp ^0.4`), empty features, checksums, `pubtime` |
| crates.io API, dtoa-short | https://crates.io/api/v1/crates/dtoa-short | licence field per version (`MPL-2.0`), download counts, repository, description; `rust_version`/`edition` null |
| crates.io API, reverse deps | https://crates.io/api/v1/crates/dtoa-short/reverse_dependencies | cssparser `^0.3` is the one direct dependent |
| Sparse index, cssparser | https://index.crates.io/cs/sp/cssparser | dtoa-short requirement and `rust_version` for 0.33.0–0.38.0 |
| crates.io API, cssparser | https://crates.io/api/v1/crates/cssparser | current version 0.38.0, licence, downloads |
| crates.io API, dtoa | https://crates.io/api/v1/crates/dtoa/1.0.11 ; https://index.crates.io/dt/oa/dtoa | licence `MIT OR Apache-2.0`, `rust_version` 1.68, version list |
| crates.io API, ryu | https://crates.io/api/v1/crates/ryu | version 1.0.23, licence (bench comparator) |
| README at the 0.4.0 commit | https://raw.githubusercontent.com/upsuper/dtoa-short/5aef6b4533b61bb662f9b09bf6afd1da219da7d4/README.md | badges only, no claims |
| Manifest at the 0.4.0 commit | `…/5aef6b4533b61bb662f9b09bf6afd1da219da7d4/Cargo.toml` | version, include list, deps, no edition, no rust-version, no features |
| Licence file at the 0.4.0 commit | `…/5aef6b4533b61bb662f9b09bf6afd1da219da7d4/LICENSE` | first lines and line count only: MPL 2.0 text, 373 lines |
| CI file at the 0.4.0 commit | `…/5aef6b4533b61bb662f9b09bf6afd1da219da7d4/.travis.yml`, `.gitignore` | how tests run. `CHANGELOG.md`, `.github/workflows/ci.yml` and `rust.yml` returned 404 (do not exist) |
| Commit list | `gh api repos/upsuper/dtoa-short/commits` (first page: SHA, date, title only) | identifying the 0.4.0 commit; commit titles |
| Repository info | `gh api repos/upsuper/dtoa-short` | licence detected `MPL-2.0`, default branch |
| Tags | `gh api repos/upsuper/dtoa-short/tags` | empty: no tags |
| File tree at the 0.4.0 commit | GitHub GraphQL `repository.object(expression: "<sha>:")` (names and byte sizes only) | `src/lib.rs` (8271 B), `tests/basic.rs` (5555 B), root files |
| Pull requests | GitHub GraphQL: titles and states of PRs #1–#10; body and comments of PR #10 (discussion text only, no diff) | origin of 0.4.0 (non-finite handling), maintainer's "published as 0.4.0" comment |
| Issues | GitHub GraphQL `issues(first:30)` | none exist (issues enabled) |
| `tests/basic.rs` at the 0.4.0 commit | `…/5aef6b4533b61bb662f9b09bf6afd1da219da7d4/tests/basic.rs` | saved in the lab under a `.grep-only` name; only `wc -l`, `grep -c '#[test]'`, a grep of `extern crate`/`use`/`mod`/`cfg` lines, and a grep for `dtoa_short::…` / `float_cmp::…` path occurrences were run on it |
| `src/lib.rs` at the 0.4.0 commit | `…/5aef6b4533b61bb662f9b09bf6afd1da219da7d4/src/lib.rs` | saved under a `.grep-only` name, never displayed; only `wc -l`, `grep -c '#[test]'` (0) and a grep for `#[cfg(test)]`/`mod`/`#![` lines were run, to establish that it holds no test module. That grep also printed four non-test lines (the `no_std` attribute, an `extern crate` of the dependency, two `use` lines of `core` items); nothing from them is used in this spec beyond the `no_std` fact, which the black-box probe establishes independently |
| Rendered API docs, dtoa-short 0.4.0 | generated locally with `cargo doc -p dtoa-short@0.4.0 --no-deps`; item pages (`index`, `fn.write`, `struct.Notation`, `enum.Error`, `trait.Floating`, `type.DtoaResult`) converted to text with the lab's `html2txt.py`, which drops `[src]` links; link `title` attributes read to resolve `Write`, `fmt::Error`, `dtoa::Float`. The `target/doc/src/` tree was never opened. Public equivalent: https://docs.rs/dtoa-short/0.4.0/dtoa_short/ | every signature, impl list, derive, doc sentence |
| Rendered API docs, dtoa-short 0.3.5 | same method, separate target dir | 0.3.5 signatures for the version diff and for cssparser |
| Rendered API docs, dtoa 1.0.11 | `cargo doc -p dtoa --no-deps`: crate page, `trait.Float`, `struct.Buffer`. Public: https://docs.rs/dtoa/1.0.11/dtoa/ | sealed `Float`, "port of Milo Yip's dtoa.h", `format_finite` |
| Rendered API docs, cssparser 0.38.0 | `cargo doc -p cssparser --no-deps`: `trait.ToCss`, `enum.Token`, `fn.serialize_identifier`, `color/fn.serialize_color_alpha`, directory listing. Public: https://docs.rs/cssparser/0.38.0/cssparser/ | which number-serialising APIs to probe |
| Papers / standards | F. Loitsch, "Printing Floating-Point Numbers Quickly and Accurately with Integers", PLDI 2010 (Grisu); U. Adams, "Ryū", PLDI 2018; IEEE 754-2019 (binary32/binary64 layouts) | background for naming Grisu2 and Ryu; no text copied |

## What was NOT read

Any implementation source of dtoa-short (beyond the greps recorded above) or of cssparser:
no file under `src/` on GitHub was displayed, no docs.rs source view, no `[src]` link, nothing
in cargo's local registry source cache (cargo unpacked the crates there to build them; never opened),
no crate tarball contents, no test bodies, no PR diffs, no `target/doc/src/`. No code from any
source was pasted into this spec; the signature blocks in `01-api.md` restate interface only.
Panic messages from the Rust runtime were not encountered.

## Versions used in the lab

dtoa-short 0.4.0 (index checksum `8734e50d…3fe5`) and 0.3.5 (`cd1511a7…3c87`, renamed
dependency `dtoa_short_035`), dtoa 1.0.11, ryu 1.0.23, cssparser 0.38.0, rand 0.8.
Toolchain rustc 1.100.1 / cargo 1.100.1, aarch64-apple-darwin, macOS 27.2, Apple M3 Max,
16 cores, 64 GB. Every cargo command ran with `CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0`;
exhaustive checks used the release profile and at most 4 threads.

## Lab

The spec author's scratch lab: a cargo project `speclab` (edition 2024, `publish = false`),
never committed anywhere. All code in it is the spec author's own.

| File (relative) | What it does |
|---|---|
| `Cargo.toml` | deps `dtoa-short = "=0.4.0"`, `dtoa_short_035 = { package = "dtoa-short", version = "=0.3.5" }`, `ryu`, `dtoa`, `cssparser = "=0.38.0"`, `rand` (small_rng) |
| `src/lib.rs` | the model: `model_from_text` (section 5 of `02-output-format.md`, with a half-up / half-even switch), `model_f32`/`model_f64` (source text from dtoa), `model_*_ryu` (source text from ryu), `real_f32`/`real_f64` (calls dtoa-short `write_unchecked`), `rounded_digits` (digit-only comparison), a fixed stack buffer `Buf` implementing `fmt::Write` |
| `src/bin/probe.rs` | first survey of outputs, `Error` Display/Debug, `write_unchecked` on non-finite |
| `src/bin/probe2.rs` | carry and threshold probes, side by side with dtoa, ryu and std output |
| `src/bin/quick.rs` | spot-check of the model against the crate |
| `src/bin/writer.rs` | recording writer (call segmentation, `write_char`/`write_fmt` use, append) and fail-after-N-bytes writer for every N |
| `src/bin/exhaustive_f32.rs` | all 2^32 `f32` patterns: crate vs model, `Notation`, non-finite refusal, half-even and ryu-digit counterfactuals (4 threads, 445 s) |
| `src/bin/check_f64.rs` | the six `f64` sets of `02-output-format.md` section 9 (targeted + 100 M random, 4 threads) |
| `src/bin/dtoa_layout.rs` | checks the description of dtoa's text layout on all `f32` and 50 M `f64`; digit-only comparison against ryu digits and exact-value rounding |
| `src/bin/versiondiff.rs` | 0.3.5 `write` vs 0.4.0 `write_unchecked` on all `f32` and 50 M random `f64` |
| `src/bin/edge_table.rs` | generates the `03-edge-cases.md` table, asserting each finite row equals the model |
| `src/bin/digits.rs`, `src/bin/n49.rs` | print dtoa vs ryu digits and exact values for single inputs used as examples |
| `src/bin/cssparser_probe.rs` | cssparser `ToCss`/`Token` serialisation vs dtoa-short 0.3.5 (`05-dependents.md`) |
| `src/bin/bench.rs` | timings of `06-performance.md` |
| `nostd-probe/` | `#![no_std]` crate calling `dtoa_short::write`, built for `thumbv7em-none-eabi` |
| `sealed-probe/` | tries to implement `Floating` for a newtype; fails with E0277 (sealed) |
| `html2txt.py` | rustdoc HTML to text, skipping `[src]` links, scripts and navigation |
| `upstream/*.grep-only` | the two downloaded upstream files, only ever grepped as recorded above |
| `notes/` | index/API JSON, doc text renderings, probe outputs, `exhaustive_f32.out`, `check_f64.out`, `dtoa_layout.out`, `versiondiff.out`, `cssparser_probe.txt`, `edge_table.md`, `bench.md`, `bench-run2.md` |

Commands run (all cargo commands with the environment above):

    rustc --version; cargo --version; sysctl -n machdep.cpu.brand_string hw.ncpu hw.memsize; uptime; df -h
    curl -s https://index.crates.io/dt/oa/dtoa-short ; …/cs/sp/cssparser ; …/dt/oa/dtoa
    curl -s -A "speclab-client (generic)" https://crates.io/api/v1/crates/{dtoa-short,cssparser,ryu,dtoa/1.0.11}
    curl -s -A "speclab-client (generic)" https://crates.io/api/v1/crates/dtoa-short/reverse_dependencies
    curl -s https://raw.githubusercontent.com/upsuper/dtoa-short/<sha>/{README.md,Cargo.toml,LICENSE,.travis.yml,.gitignore,CHANGELOG.md,.github/workflows/*.yml}
    curl -s -o upstream/<name>.grep-only …/<sha>/{src/lib.rs,tests/basic.rs}; wc -l; grep -c; grep -nE '(use|extern crate|mod|cfg)'
    gh api repos/upsuper/dtoa-short{,/tags,/commits}; gh api graphql (tree names/sizes, tags, issues, PR titles, PR #10 discussion)
    cargo init; cargo build; cargo doc -p dtoa-short@0.4.0 --no-deps; CARGO_TARGET_DIR=target-doc035 cargo doc -p dtoa-short@0.3.5 --no-deps
    cargo doc -p dtoa --no-deps; cargo doc -p cssparser --no-deps
    (nostd-probe) cargo build --target thumbv7em-none-eabi; (sealed-probe) cargo check
    cargo run --bin probe | probe2 | writer; cargo run --release --bin quick | edge_table | digits | n49 | cssparser_probe
    ./target/release/exhaustive_f32; ./target/release/check_f64 100000000; ./target/release/dtoa_layout; ./target/release/versiondiff
    ./target/release/bench   (three times; the first aborted on a too-small buffer)

No git commands were run in the figtrim repository; only `docs/spec/` was written there.
