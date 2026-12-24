# Contributing to figtrim

Thanks for helping. Bug reports with the float that formats wrongly (its bit pattern helps),
benchmark results from other machines, and fixes are all welcome.

## Ground rules

- **Clean room.** figtrim is an independent implementation. Do not copy, paraphrase or consult
  the source code of dtoa-short or any other copyleft library when writing code here. Its
  public documentation and black-box behaviour are fine. If you have read its source recently,
  say so in the PR and limit yourself to tests and documentation.
- **No `unsafe`.** The crate has `#![forbid(unsafe_code)]`; CI checks it.
- **Files stay at or under 250 lines.** Split along a real seam.
- **Tests first.** A bug fix starts with a failing test. A new check is shown to fail once
  (break the code, watch the test go red, restore) and the PR says how.
- **Compatibility.** Output follows `docs/spec/` and `docs/COMPAT.md` byte for byte. A
  deliberate difference from dtoa-short 0.4 needs a row in `docs/COMPAT.md` and a named test.

## Before you open a pull request

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
bash scripts/guards.sh
bash compat/run-upstream-suite.sh "$(mktemp -d)"
```

The exhaustive check (`cargo run --release -p figtrim-oracle -- f32-all --threads 4`) compares
every one of the 2^32 f32 values with dtoa-short 0.4.0; run it when you touch the digit or
rounding code. If you claim a speed-up, include the JSON lines from `scripts/bench` for before
and after, run on the same idle machine.

## Licence

figtrim is licensed under either of MIT or Apache-2.0 at your option. Unless you explicitly
state otherwise, any contribution intentionally submitted for inclusion in figtrim by you,
as defined in the Apache-2.0 licence, shall be dual licensed as above, without any additional
terms or conditions.
