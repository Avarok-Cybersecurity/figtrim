//! Prints one JSON line per (family, workload, contender) cell: the median ns per value over
//! SAMPLES timed passes, single thread, after one warm-up pass. scripts/bench/drive.mjs runs it
//! once per workload in fresh processes and adds the machine facts to each line.
//! Usage: figtrim-bench list | figtrim-bench <family>/<workload>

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
    let mut samples: Vec<f64> = (0..SAMPLES).map(|_| time_pass(values, &mut sink, &f)).collect();
    samples.sort_by(f64::total_cmp);
    println!(
        "{{\"family\":\"{ty}\",\"workload\":\"{workload}\",\"contender\":\"{contender}\",\"version\":\"{version}\",\"n\":{},\"nsPerOp\":{:.3},\"samples\":{SAMPLES},\"threads\":1}}",
        values.len(),
        samples[SAMPLES / 2]
    );
}

macro_rules! suite {
    ($ty:ty, $name:expr, $workload:expr, $values:expr, $only:expr) => {{
        let v: &[$ty] = $values;
        let (ty, w) = ($name, $workload);
        if $only == "list" {
            println!("{ty}/{w}");
        } else if $only == format!("{ty}/{w}") {
            // Each contender is called from its own non-inlined function, once: the shape of a
            // serialiser that wraps the formatter (cssparser's write_numeric, for example), and
            // the same for every contender, so no loop is optimised across calls.
            #[inline(never)]
            fn ours(s: &mut Sink, x: $ty) {
                figtrim::write(s, x).unwrap();
            }
            #[inline(never)]
            fn short_04(s: &mut Sink, x: $ty) {
                dtoa_short_04::write(s, x).unwrap();
            }
            #[inline(never)]
            fn short_03(s: &mut Sink, x: $ty) {
                dtoa_short_03::write(s, x).unwrap();
            }
            #[inline(never)]
            fn grisu(s: &mut Sink, x: $ty) {
                s.push_str(dtoa::Buffer::new().format_finite(x));
            }
            #[inline(never)]
            fn ryu(s: &mut Sink, x: $ty) {
                s.push_str(ryu::Buffer::new().format_finite(x));
            }
            #[inline(never)]
            fn std(s: &mut Sink, x: $ty) {
                write!(s, "{}", x).unwrap();
            }
            cell(ty, w, "figtrim", "0.1.0", v, ours);
            cell(ty, w, "dtoa-short", "0.4.0", v, short_04);
            cell(ty, w, "dtoa-short-0.3", "0.3.5", v, short_03);
            cell(ty, w, "dtoa", "1.0.11", v, grisu);
            cell(ty, w, "ryu", "1.0.23", v, ryu);
            cell(ty, w, "std", "rustc", v, std);
            // The floor: copying the finished text (dtoa-short's, which is figtrim's) into the
            // sink, i.e. the writer's share of every contender's time. Indexed by position, so it
            // touches no float at all.
            let texts: Vec<String> = v
                .iter()
                .map(|&x| {
                    let mut s = String::new();
                    dtoa_short_04::write(&mut s, x).unwrap();
                    s
                })
                .collect();
            let idx: Vec<usize> = (0..v.len()).collect();
            cell(ty, w, "floor", "copy", &idx, |s, i| s.push_str(&texts[i]));
        }
    }};
}

fn main() {
    let only = std::env::args().nth(1).expect("usage: figtrim-bench list | <family>/<workload>");
    for (workload, values) in data::f32_sets() {
        suite!(f32, "f32", workload, &values, only);
    }
    for (workload, values) in data::f64_sets() {
        suite!(f64, "f64", workload, &values, only);
    }
}
