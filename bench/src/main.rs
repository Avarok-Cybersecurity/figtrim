//! Prints one JSON line per (type, workload, contender) cell: the median ns per value over
//! SAMPLES timed passes, single thread, after one warm-up pass. Machine facts come from the
//! environment (scripts/bench sets them), so this binary does no probing of its own.
//! Usage: figtrim-bench [--filter <substring>]

use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

mod data;

const SAMPLES: usize = 5;

/// The output sink every contender writes into: a reused String, cleared per value.
type Sink = String;

fn time_pass<T: Copy>(values: &[T], sink: &mut Sink, f: &impl Fn(&mut Sink, T)) -> f64 {
    let start = Instant::now();
    for &v in values {
        sink.clear();
        f(sink, black_box(v));
        black_box(&*sink);
    }
    start.elapsed().as_nanos() as f64 / values.len() as f64
}

fn cell<T: Copy>(
    ty: &str,
    workload: &str,
    contender: &str,
    version: &str,
    values: &[T],
    f: impl Fn(&mut Sink, T),
) {
    let mut sink = Sink::with_capacity(64);
    time_pass(values, &mut sink, &f);
    let mut samples: Vec<f64> = (0..SAMPLES)
        .map(|_| time_pass(values, &mut sink, &f))
        .collect();
    samples.sort_by(f64::total_cmp);
    let meta = std::env::var("FIGTRIM_BENCH_META").unwrap_or_default();
    println!(
        "{{\"type\":\"{ty}\",\"workload\":\"{workload}\",\"contender\":\"{contender}\",\"version\":\"{version}\",\"n\":{},\"nsPerOp\":{:.3},\"samples\":{SAMPLES},\"threads\":1{meta}}}",
        values.len(),
        samples[SAMPLES / 2]
    );
}

macro_rules! suite {
    ($ty:ty, $name:expr, $workload:expr, $values:expr, $filter:expr) => {{
        let v: &[$ty] = $values;
        let (ty, w) = ($name, $workload);
        if format!("{ty}/{w}").contains($filter) {
            cell(ty, w, "figtrim", "0.1.0", v, |s, x| {
                figtrim::write(s, x).unwrap();
            });
            cell(ty, w, "dtoa-short", "0.4.0", v, |s, x| {
                dtoa_short_04::write(s, x).unwrap();
            });
            cell(ty, w, "dtoa-short-0.3", "0.3.5", v, |s, x| {
                dtoa_short_03::write(s, x).unwrap();
            });
            cell(ty, w, "dtoa", "1.0.11", v, |s, x| {
                s.push_str(dtoa::Buffer::new().format_finite(x))
            });
            cell(ty, w, "ryu", "1.0.23", v, |s, x| {
                s.push_str(ryu::Buffer::new().format_finite(x))
            });
            cell(ty, w, "std", "rustc", v, |s, x| write!(s, "{}", x).unwrap());
        }
    }};
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let filter = args
        .iter()
        .position(|a| a == "--filter")
        .and_then(|i| args.get(i + 1))
        .map_or("", String::as_str);
    for (workload, values) in data::f32_sets() {
        suite!(f32, "f32", workload, &values, filter);
    }
    for (workload, values) in data::f64_sets() {
        suite!(f64, "f64", workload, &values, filter);
    }
}
