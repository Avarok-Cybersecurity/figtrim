//! Benchmark inputs, seeded and reproducible. "css" sets are the numbers a style engine
//! serialises: k/d for every integer k in -100000..=100000, as in docs/spec/06-performance.md.

const RANDOM_N: usize = 2_000_000;

struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

fn css<T>(div: f64, cast: impl Fn(f64) -> T) -> Vec<T> {
    (-100_000..=100_000)
        .map(|k| cast(f64::from(k) / div))
        .collect()
}

pub fn f32_sets() -> Vec<(&'static str, Vec<f32>)> {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let random: Vec<f32> = std::iter::repeat_with(|| f32::from_bits(rng.next_u64() as u32))
        .filter(|v| v.is_finite())
        .take(RANDOM_N)
        .collect();
    vec![
        ("random-bits", random),
        (
            "css-k/10",
            (-100_000..=100_000).map(|k| k as f32 / 10.0).collect(),
        ),
        (
            "css-k/100",
            (-100_000..=100_000).map(|k| k as f32 / 100.0).collect(),
        ),
        (
            "css-k/3",
            (-100_000..=100_000).map(|k| k as f32 / 3.0).collect(),
        ),
        (
            "css-k/7",
            (-100_000..=100_000).map(|k| k as f32 / 7.0).collect(),
        ),
    ]
}

pub fn f64_sets() -> Vec<(&'static str, Vec<f64>)> {
    let mut rng = Rng(0xD1B5_4A32_D192_ED03);
    let random: Vec<f64> = std::iter::repeat_with(|| f64::from_bits(rng.next_u64()))
        .filter(|v| v.is_finite())
        .take(RANDOM_N)
        .collect();
    vec![
        ("random-bits", random),
        ("css-k/10", css(10.0, |x| x)),
        ("css-k/100", css(100.0, |x| x)),
        ("css-k/3", css(3.0, |x| x)),
        ("css-k/7", css(7.0, |x| x)),
    ]
}
