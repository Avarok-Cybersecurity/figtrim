# figtrim design

figtrim formats `f32` and `f64` as short decimal text (6 and 15 significant digits) with output
identical to the dtoa-short crate, 0.4.0 at the root and 0.3.5 in `figtrim::v0_3`. It was written
from the clean-room behavioural specification in [spec/](spec/), from Loitsch's Grisu2 paper and
from the permissively licensed `dtoa` crate; nobody who wrote figtrim code read the source of
dtoa-short.

| Chapter | Contents |
|---|---|
| [01 Interface](design/01-interface.md) | the API being matched, the migration line, deliberate differences |
| [02 Architecture](design/02-architecture.md) | the pipeline: source digits, rounding, layout, one write |
| [03 Speed](design/03-speed.md) | where dtoa-short's time goes, the mechanism, measured steps |
| [04 Proof](design/04-proof.md) | the exhaustive `f32` check, `f64` sets, property tests, the upstream suite, negative controls |
| [05 Benchmarks](design/05-bench.md) | workloads, method, honesty rules |
| [COMPAT.md](COMPAT.md) | one row per public item of the target: same or differs |

Laws that apply to every file: no `unsafe` (`#![forbid(unsafe_code)]`), no I/O in the core (the
caller's `core::fmt::Write` is the only side effect, at the edge), no allocation, no panics,
`no_std`, files at or under 250 lines, and a test that fails first for every behaviour.

## Fuzzing

The target `write` in `fuzz/` runs for two minutes on every pull request and push and for half an hour every week
(`.github/workflows/fuzz.yml`), with overflow checks. It takes `f64` and `f32` values by their bits and as the nearest
value to a decimal number, and compares the text and the notation of both interfaces with dtoa-short 0.4.0 and 0.3.5,
run as black boxes. It also reads the text back, and writes to a destination that is exactly large enough and to one
that is a byte short.

Not covered: `write_unchecked` of the 0.4 interface on NaN and infinities by itself; the 0.3 interface, which is the same
call, is compared there.
