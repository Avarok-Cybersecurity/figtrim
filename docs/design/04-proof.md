# 04 Proof

figtrim claims byte-identical output to dtoa-short. Four independent checks back it, and each
was shown to fail on broken code.

| Check | What it covers | Where |
|---|---|---|
| Exhaustive `f32` | all 4,294,967,296 bit patterns: text, `Notation`, the `NonFinite` error with nothing written, `write_unchecked`, and the 0.3.5 interface, against dtoa-short 0.4.0 and 0.3.5 | `oracle/` (`figtrim-oracle f32-all`), CI job `oracle` on every pull request |
| `f64` random | 200 million random bit patterns locally; 50 million per CI run, seeded by the run id so each run covers new values | `figtrim-oracle f64-random` |
| `f64` targeted | about 7 million values: every power of ten and its neighbours, every layout threshold (`1e-7`, `1e21`), half-way ties at digit 16, carries such as `9.999999999999999e20`, every whole number below 2,000,000 and every `10^k - 1`, subnormals, the extremes, NaN and infinities | `figtrim-oracle f64-targeted` |
| Property tests | random bits, CSS-like quotients and decimal literals, on every `cargo test` | `tests/differential.rs` |
| Upstream suite | dtoa-short 0.4.0's own `tests/basic.rs`, fetched at a pinned commit and run unmodified | `compat/run-upstream-suite.sh`, CI job `upstream` |
| Unit tests | the spec's worked examples, the writer contract (one `write_str`, nothing written on error, text appended), `Display` texts, the integer logarithm used for the cached power | `src/tests.rs`, `src/round.rs` |

## Negative controls

- Rounding changed from half-up to half-down: 6 unit tests fail, 3 of the 4 property tests find a
  counterexample, and the oracle reports 100,138 mismatches in 1,000,000 random `f64`. dtoa-short's
  own suite still passes, because it compares round trips approximately, which is why it is not
  the only check.
- During development every change was run through the oracle (the `f64` sets and at least 134
  million `f32` values) before it was kept, and the full `f32` run was repeated on the final code.

## What is not proven

`f64` has 2^64 values; the random and targeted sets cover about 210 million of them. The targeted
set concentrates on where an implementation of Grisu2 or of the layout is most likely to differ:
powers of ten, ties, carries and thresholds.
