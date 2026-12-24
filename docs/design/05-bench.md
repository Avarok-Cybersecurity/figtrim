# 05 Benchmarks

## Contenders

| Contender | Why it is here |
|---|---|
| figtrim 0.1.0 | this crate |
| dtoa-short 0.4.0 | the crate figtrim replaces |
| dtoa-short 0.3.5 | the version `cssparser` 0.38 depends on |
| dtoa 1.0.11 | the Grisu2 shortest-digits printer dtoa-short is built on; different output |
| ryu 1.0.23 | the usual shortest round-trip printer; different output |
| std `Display` | the standard library's shortest round-trip output; different output |
| copy only (floor) | copying figtrim's finished text into the output `String`: the writer's share of every contender's time |

Only the two dtoa-short versions produce the same text as figtrim; the others are reference points.

## Workloads

Every workload is a fixed, seeded set of values, formatted one at a time into a reused `String`
cleared before each value.

| Workload | Values |
|---|---|
| `random-bits` | 2,000,000 random bit patterns, non-finite ones skipped |
| `css-integers` | every whole number from -100,000 to 100,000 |
| `css-k/10`, `css-k/100` | k/10 and k/100 for every integer k from -100,000 to 100,000: lengths and percentages with one or two decimals |
| `css-k/3`, `css-k/7` | k/3 and k/7: values that need all 6 or 15 digits and are rounded |

## Method

- One thread. Each process runs one workload for every contender: a warm-up pass, then 5 timed
  passes; the process reports the median pass.
- `scripts/bench/drive.mjs` runs every workload in 5 fresh processes in random order and appends
  one JSON line per cell to `bench/results/<date>-<machine>.jsonl`, with the CPU, core count,
  memory, OS, rustc version and the one-minute load average at the start of the process.
- The README tables, the charts (`assets/bench-*.svg`) and every number quoted on the site are
  medians over those processes, computed by `scripts/bench-charts.mjs`; CI fails if they are stale.
- Pinned versions: `bench/Cargo.toml` uses `=` requirements and the lock file is committed.

## Honesty rules

- A workload where figtrim gains less than elsewhere is shown, and the README's "What this does not
  prove" names it.
- The load average is recorded on every line and printed with the tables; the development machine
  is shared, so absolute numbers carry noise that ratios measured in the same process mostly cancel.
