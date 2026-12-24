# dtoa-short 0.4.0: the target's own test suite

Pinned to commit **`5aef6b4533b61bb662f9b09bf6afd1da219da7d4`** of github.com/upsuper/dtoa-short
(the repository has **no tags**; this is the commit whose manifest says 0.4.0, committed
16 seconds before the 0.4.0 publish time; see `00-overview.md`). The spec author looked only
at file names and sizes, line counts, `#[test]` counts and a `grep` of `use` / `extern crate` /
`mod` / `cfg` lines. No test body was read.

## Files

| Path | Kind | Size | Lines | `#[test]` fns | Notes |
|---|---|---|---|---|---|
| `tests/basic.rs` | integration test crate (the only test file) | 5555 bytes | 175 | **7** | public API only (integration tests are separate crates) |
| `src/lib.rs` | the library | 8271 bytes | 267 | **0** | contains **no** `#[cfg(test)]` module and no `#[test]` fns |
| rendered-doc example on `Floating::write_unchecked` | doctest | — | — | 1 | lives in the library source, so it runs only as part of the upstream crate; its content (format `1.25_f64`, expect `"1.25"`) is restated in `01-api.md` |

There are no benches, no examples, no build script, no `tests/` data files. The tests are
**not** in the published crate (the manifest `include` list is `src/*.rs`, `Cargo.toml`,
`LICENSE`), so they must be fetched from GitHub.

Raw URL (fetch at CI time; never commit the file into the replacement's repository):

`https://raw.githubusercontent.com/upsuper/dtoa-short/5aef6b4533b61bb662f9b09bf6afd1da219da7d4/tests/basic.rs`

## Imports of `tests/basic.rs` (grep of `extern crate` / `use` lines)

```text
line 5:  extern crate dtoa;
line 6:  extern crate dtoa_short;
line 7:  extern crate float_cmp;
line 9:  use dtoa_short::{Error, Floating, Notation};
line 10: use float_cmp::ApproxEqUlps;
line 11: use std::fmt;
line 12: use std::ops::Range;
```

No `mod` and no `cfg` lines. The path `dtoa_short::write` also appears three times in the
file (grep of `dtoa_short::` paths), so the free function is called by its full path.

What a replacement must provide for the file to compile unchanged:

- a library crate **named `dtoa_short`** exporting `Error`, `Floating`, `Notation` and `write`
  at its root (and, since the file names the trait methods through `Floating`, the trait's
  method names `write` / `write_unchecked`; see `01-api.md`);
- crate **`dtoa`** 1.x reachable as `extern crate dtoa` from the test (the test talks to
  dtoa directly, which suggests it compares against dtoa's own output);
- crate **`float_cmp`** 0.4 (`ApproxEqUlps` trait), the upstream dev-dependency;
- `std` (the test file is not `no_std`).

The file uses 2015-edition style `extern crate`, which also compiles in later editions.

## How upstream runs it

`.travis.yml`: `language: rust`, toolchains stable / beta / nightly (nightly may fail),
`cache: cargo`, no custom script, so Travis's default for Rust applies
(`cargo build --verbose` then `cargo test --verbose`). There are no features to vary.

## Running it against a replacement (suggestion)

A shim package, for example `dtoa-short-shim`, with `[lib] name = "dtoa_short"` whose
`lib.rs` re-exports the replacement's items under the four names above (`Notation`, `Error`,
`DtoaResult` for completeness, `Floating`, `write`), dev-dependencies `dtoa = "1"` and
`float-cmp = "0.4"`, and a CI step that downloads the raw URL above into
`shim/tests/basic.rs` and runs `cargo test` in the shim. Implementers read only the pass/fail
output and assertion messages.

Caveat for the shim: `Floating` upstream has the supertrait `dtoa::Float`. If the replacement's
trait has a different supertrait, test code that only *calls* `Floating` methods on `f32` /
`f64` still compiles; code that names `dtoa::Float` as a bound would not. The grep shows no
`dtoa::Float` import, but `extern crate dtoa` is present, so the shim should keep `dtoa` 1.x
available.
