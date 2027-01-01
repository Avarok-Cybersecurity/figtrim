# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Documentation

- Every shown install line pins the exact version, and [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) counts the
  dependencies on all levels beside those of dtoa-short. CI checks the pins.

## [0.1.0] - 2026-12-24

### Added

- `write`, `Floating` (`write`, `write_unchecked`), `Notation`, `Error` and `DtoaResult` with the
  public API of dtoa-short 0.4.0, and the 0.3.5 API in `figtrim::v0_3`, for `f32` (6 significant
  digits) and `f64` (15).
- Output identical to dtoa-short on all 4,294,967,296 `f32` values and on every `f64` tested,
  checked in CI against the published crates; dtoa-short's own tests run unmodified in CI.
- `no_std`, no dependencies, no `unsafe`, Rust 1.65.

### Differences from dtoa-short 0.4.0

- `Floating`'s supertrait is a private sealing trait instead of `dtoa::Float`.
- See [docs/COMPAT.md](docs/COMPAT.md) for every row.

[Unreleased]: https://github.com/Avarok-Cybersecurity/figtrim/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/figtrim/releases/tag/v0.1.0
