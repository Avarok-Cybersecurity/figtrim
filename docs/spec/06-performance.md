# dtoa-short 0.4.0: performance

## Claims made by the target

- **None.** The README (badges only: crates.io version, Travis, Codecov), the registry
  description ("Serialize float number and truncate to certain precision") and the rendered
  docs make no speed claim and publish no benchmark. The repository has no issues and no
  bench files.
- One merged pull request is performance-motivated by its title: #7, "Don't check dtoa output
  for utf-8 validity in release builds" (released in 0.3.3, 2020-12-11). Only the title was read.
- The only dependency, `dtoa` 1.x, describes itself as "fast conversion of floating point
  primitives to decimal strings" and points to an external dtoa-benchmark chart; that claim
  is about dtoa, not dtoa-short.

So the speed a replacement must beat is whatever the lab measures below; there is no published
figure to quote.

## Lab timings

Setup: release profile (`opt-level = 3`, no LTO, default codegen units), rustc 1.100.1
(aarch64-apple-darwin), Apple M3 Max (16 cores, 64 GB), macOS 27.2. The machine was busy with
other work (load average 20–31 during the runs), so absolute numbers are noisy; the ratios
between columns of one run are the useful part. Single thread. Each cell is the median of 7
passes over the dataset, in **ns per value**, writing into a reused 512-byte stack buffer that
implements `core::fmt::Write` (cleared before each value), inputs passed through
`std::hint::black_box`.

Columns:

- **dtoa-short 0.4.0**: `dtoa_short::write(&mut buf, x)`.
- **dtoa-short 0.3.5**: the same call on 0.3.5.
- **ryu**: ryu 1.0.23 `Buffer::format_finite(x)` then one `write_str` (shortest round-trip,
  full precision: a different output, shown as a speed reference).
- **dtoa**: dtoa 1.0.11 `Buffer::format_finite(x)` then one `write_str` (dtoa-short's digit
  source, full precision).
- **std**: `write!(buf, "{}", x)` (shortest round-trip, plain notation always).

Datasets: "random finite bits" = 2 M uniformly random bit patterns with non-finite ones removed
(seeded); "k/d" = `k as T / d` for every integer `k` in −100 000..=100 000 (200 001 values,
CSS-like numbers).

Run 1:

| dataset | n | dtoa-short 0.4.0 | dtoa-short 0.3.5 | ryu | dtoa | std `{}` |
|---|---|---|---|---|---|---|
| f32 random finite bits | 1992238 | 143.6 | 139.3 | 44.6 | 94.5 | 113.5 |
| f64 random finite bits | 1999047 | 167.9 | 137.6 | 38.7 | 94.5 | 119.0 |
| f32 k/10 | 200001 | 55.6 | 52.9 | 22.6 | 40.2 | 55.1 |
| f64 k/10 | 200001 | 59.4 | 54.1 | 39.2 | 42.8 | 54.7 |
| f32 k/100 | 200001 | 59.2 | 53.0 | 21.9 | 41.4 | 58.8 |
| f64 k/100 | 200001 | 67.0 | 66.5 | 41.0 | 50.5 | 67.7 |
| f32 k/3 | 200001 | 67.4 | 65.2 | 19.5 | 44.3 | 43.8 |
| f64 k/3 | 200001 | 67.9 | 63.9 | 26.2 | 50.4 | 48.0 |
| f32 k/7 | 200001 | 61.7 | 60.2 | 16.8 | 44.6 | 53.3 |
| f64 k/7 | 200001 | 79.2 | 77.4 | 23.3 | 62.8 | 67.6 |

Run 2 (immediately after, same binary):

| dataset | n | dtoa-short 0.4.0 | dtoa-short 0.3.5 | ryu | dtoa | std `{}` |
|---|---|---|---|---|---|---|
| f32 random finite bits | 1992238 | 101.4 | 106.0 | 35.3 | 86.4 | 92.6 |
| f64 random finite bits | 1999047 | 115.5 | 101.9 | 35.9 | 81.6 | 98.9 |
| f32 k/10 | 200001 | 43.3 | 48.3 | 20.3 | 35.9 | 47.7 |
| f64 k/10 | 200001 | 50.8 | 46.1 | 28.6 | 33.3 | 44.6 |
| f32 k/100 | 200001 | 46.5 | 44.4 | 19.6 | 34.9 | 45.8 |
| f64 k/100 | 200001 | 48.7 | 45.7 | 28.5 | 37.7 | 49.2 |
| f32 k/3 | 200001 | 53.4 | 57.0 | 17.6 | 40.6 | 47.3 |
| f64 k/3 | 200001 | 71.8 | 70.8 | 28.5 | 50.5 | 45.3 |
| f32 k/7 | 200001 | 50.0 | 48.0 | 13.8 | 35.8 | 44.4 |
| f64 k/7 | 200001 | 65.8 | 59.6 | 18.0 | 45.3 | 44.5 |

(An earlier aborted run, before the buffer was enlarged for std's long plain output, measured
f32 random bits at 104.1 / 105.1 / 39.0 / 77.1 ns for the first four columns.)

## Reading the numbers

- dtoa-short costs roughly **dtoa's time plus 10–75 ns** for the rounding and re-layout, i.e.
  about 1.2–1.8× dtoa, 1.5–4× ryu, and about the same as or slower than std `{}` (which prints
  more digits).
- 0.4.0 and 0.3.5 are within noise of each other (the finiteness check costs nothing visible).
- Short CSS-like values (k/10, k/100) are cheaper than random bit patterns for every printer.
- Headroom for a replacement: the digit generation itself (ryu-class printers run at
  15–45 ns here) and the second pass over the text. A replacement still has to produce
  dtoa 1.x's Grisu2 digits, not Ryu's, to be exact (`02-output-format.md` section 3), so the
  achievable floor is "fast Grisu2-equivalent digits + in-register rounding + one write".
