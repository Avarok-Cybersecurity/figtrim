# 03 Speed

## Where the time goes in dtoa-short

dtoa-short 0.4.0 calls `dtoa` to print the shortest Grisu2 representation into a buffer, then
reads that text back: it finds the digits, the point and the exponent, rounds the digit string to
6 or 15 significant digits, and writes the result out again. Its own documentation describes the
approach (spec/06-performance.md). That is two passes over text and a digit loop that runs to the
end of Grisu2's output even though only the first N+1 digits can matter.

## Mechanism

figtrim never produces the long form. It works on integers from start to finish:

1. **Digits only as far as rounding sees.** Grisu2's digits are generated up to position N+1 (7
   for `f32`, 16 for `f64`) and no further: half-up rounding reads digit N+1 only, and Grisu2's
   weed step only changes the last digit generated.
2. **No digit-by-digit extraction.** The integer part is one division when no stop can occur in
   it, and a short search otherwise. The fraction's stop is found with one multiply and compare
   per position in a double-width word, and its digits come from one multiplication.
3. **Rounding on an integer.** `(digits + 5) / 10`, a carry check and a trailing-zero strip.
4. **Layout in one pass, two digits at a time**, into a stack buffer pre-filled with `'0'`, so zero
   padding costs nothing; the text goes to the writer in one `write_str` call.
5. **Whole numbers below 10^N** (CSS lengths such as `12` or `-300`) skip Grisu2 entirely: their
   digits are their own, and nothing is rounded.

No `unsafe`, no tables beyond Grisu2's cached powers of ten and a 200-byte digit-pair table.

## Predicted and measured

The design predicted 2× on random values: the reference does Grisu2 plus a second pass over text,
figtrim does a shortened Grisu2 and no second pass. The measured ratios are in the README's
benchmark section, generated from `bench/results/`.

## The optimisation log

Every step was kept only if the oracle still reported 0 mismatches. The development machine is
shared, and the same build measured up to 50% apart between runs, so this log records what was
kept rather than per-step numbers; the final numbers are in the README, from repeated runs.

1. First correct version: Grisu2 digits cut at N+1, rounding on the integer, no text pass. Already
   about 2× dtoa-short on random values.
2. The fraction's stop position computed for all positions at once; branch-free half-up rounding.
3. Buffer pre-filled with `'0'`; the UTF-8 check run over the whole fixed-size buffer, which is
   cheaper than over a variable-length slice of it; the decimal point inserted with a fixed 16-byte
   move.
4. Whole numbers below 10^N skip Grisu2.
5. The benchmark was changed to call every contender from its own non-inlined function, the way a
   serialiser wraps the formatter. That exposed a step the earlier harness hid: out of line, the
   iterator adapter in the fraction phase was not inlined. A plain index loop fixed it (`f64` CSS
   values about 30% faster in that harness).
6. The fraction phase stops at the first position that fits instead of testing every position
   (interleaved A/B: `f64` random values 13% faster, `f64` k/7 20%, no workload slower).
7. The fraction phase computes in a double-width word, `u64` for `f32` instead of `u128` (1 to 5%).

Tried and dropped, because they measured no faster: a fraction phase that tests every position
without branching (slower than stopping at the first fit once out of line); a branch-free count of zero digits in place of
the integer stop search; division by multiplicative inverses (the compiler already emits them for
constant divisors); unrolled trailing-zero stripping (slower on CSS values); validating only the
used part of the buffer.

The stopping rule (stop within 1.25× of the floor, or after three steps in a row that each gain
under 3%) was first met after step 4: the zero-digit count, the reciprocal division and the slice
validation each gained nothing. Steps 5 to 7 came after the harness change revealed a regression
that only shows out of line; the remaining candidates (a closed form for the weed loop, fewer
bounds checks) measure within the machine's noise. The floor, measured by the benchmark as
the time to copy the finished text into the output `String`, is about 4 ns per value; the remaining
time is Grisu2's two 64-bit multiplications, the digit search and the UTF-8 check that safe Rust
needs before `write_str`.
