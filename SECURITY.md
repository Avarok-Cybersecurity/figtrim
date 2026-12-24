# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/figtrim/security/advisories/new>.

Include the figtrim version or commit, the Rust version, and a minimal program that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

figtrim formats a float into a caller-supplied `core::fmt::Write`. It performs no I/O of its
own, allocates nothing, and contains no `unsafe` code (`#![forbid(unsafe_code)]`, checked in
CI). The writer is the caller's code and may fail or panic.

**In scope**, for any `f32` or `f64` bit pattern and any writer:

- memory unsafety of any kind (none should be possible without `unsafe`; report anything that
  suggests otherwise, including a soundness bug in a dependency);
- a panic, a hang, or output that does not parse back to a float, for any input;
- output that differs from dtoa-short 0.4.0 for any input not listed in `docs/COMPAT.md`.

**Out of scope:**

- Behaviour that matches dtoa-short 0.4.0 and is documented in `docs/COMPAT.md`.
- Side channels: formatting time depends on the value.
