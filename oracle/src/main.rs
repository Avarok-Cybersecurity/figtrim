//! figtrim-oracle f32-all [--threads N] [--start HEX --end HEX]
//! figtrim-oracle f64-random --count N [--seed S] [--threads N]
//! figtrim-oracle f64-targeted
//!
//! Prints the number of values checked and every mismatch (up to 20); exits 1 on any mismatch.

use figtrim_oracle::{Checker, Rng};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

mod targeted;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn required<T: std::str::FromStr>(args: &[String], name: &str) -> T {
    let raw = arg(args, name).unwrap_or_else(|| panic!("missing {name}"));
    raw.parse()
        .unwrap_or_else(|_| panic!("bad value for {name}: {raw}"))
}

fn hex(args: &[String], name: &str) -> Option<u64> {
    arg(args, name).map(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).expect("hex"))
}

struct Report {
    checked: AtomicU64,
    bad: AtomicU64,
    samples: Mutex<Vec<String>>,
}

impl Report {
    fn new() -> Self {
        Report {
            checked: AtomicU64::new(0),
            bad: AtomicU64::new(0),
            samples: Mutex::new(Vec::new()),
        }
    }
    fn add(&self, checked: u64, mismatches: Vec<String>) {
        self.checked.fetch_add(checked, Ordering::Relaxed);
        self.bad
            .fetch_add(mismatches.len() as u64, Ordering::Relaxed);
        let mut s = self.samples.lock().expect("lock");
        let room = 20usize.saturating_sub(s.len());
        s.extend(mismatches.into_iter().take(room));
    }
    fn finish(&self, what: &str) -> ! {
        for s in self.samples.lock().expect("lock").iter() {
            println!("MISMATCH {s}");
        }
        let (n, bad) = (
            self.checked.load(Ordering::Relaxed),
            self.bad.load(Ordering::Relaxed),
        );
        println!("{what}: checked {n}, mismatches {bad}");
        std::process::exit(i32::from(bad != 0));
    }
}

fn run_chunks(
    threads: u64,
    start: u64,
    end: u64,
    report: &Report,
    f: impl Fn(u64, u64) -> (u64, Vec<String>) + Sync,
) {
    let chunk = 1u64 << 20;
    let next = AtomicU64::new(start);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let lo = next.fetch_add(chunk, Ordering::Relaxed);
                if lo >= end {
                    break;
                }
                let (n, bad) = f(lo, (lo + chunk).min(end));
                report.add(n, bad);
            });
        }
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let threads: u64 = arg(&args, "--threads").map_or(1, |t| t.parse().expect("threads"));
    let report = Report::new();
    match args.get(1).map(String::as_str) {
        Some("f32-all") => {
            let start = hex(&args, "--start").unwrap_or(0);
            let end = hex(&args, "--end").unwrap_or(1 << 32);
            run_chunks(threads, start, end, &report, |lo, hi| {
                let mut c = Checker::default();
                let bad = (lo..hi)
                    .filter_map(|b| c.check_f32(f32::from_bits(b as u32)))
                    .collect();
                (hi - lo, bad)
            });
            report.finish(&format!("f32 {start:#x}..{end:#x}"));
        }
        Some("f64-random") => {
            let count: u64 = required(&args, "--count");
            let seed: u64 =
                arg(&args, "--seed").map_or(0x9E37_79B9_7F4A_7C15, |s| s.parse().expect("seed"));
            run_chunks(threads, 0, count, &report, |lo, hi| {
                let mut c = Checker::default();
                let mut rng = Rng(seed ^ lo.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1);
                let bad = (lo..hi)
                    .filter_map(|_| c.check_f64(f64::from_bits(rng.next_u64())))
                    .collect();
                (hi - lo, bad)
            });
            report.finish(&format!("f64 random (seed {seed})"));
        }
        Some("f64-targeted") => {
            let mut c = Checker::default();
            let mut n = 0u64;
            let bad: Vec<String> = targeted::values()
                .inspect(|_| n += 1)
                .filter_map(|v| c.check_f64(v))
                .collect();
            report.add(n, bad);
            report.finish("f64 targeted");
        }
        _ => {
            eprintln!("usage: figtrim-oracle f32-all|f64-random|f64-targeted [options]");
            std::process::exit(2);
        }
    }
}
