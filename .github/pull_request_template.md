## What this changes

<!-- One or two sentences. Link the issue if there is one. -->

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes
- [ ] `cargo test --all-features` passes
- [ ] `cargo doc --no-deps` is warning-free, and new public items have doc comments
- [ ] Every tracked `.rs` file is still 250 lines or fewer
- [ ] No `unsafe` and no I/O (`#![forbid(unsafe_code)]` stays)
- [ ] Digit or rounding changes: the exhaustive f32 check and the f64 differential tests against dtoa-short 0.4.0 pass, and new behaviour has a negative control
- [ ] `CHANGELOG.md` updated under `[Unreleased]` if this changes observable behaviour
- [ ] Title follows conventional commit style, e.g. `fix(f64): carry into a new exponent`

## Notes for the reviewer

<!-- Anything non-obvious: a spec citation, a tradeoff, a regenerated table. -->
