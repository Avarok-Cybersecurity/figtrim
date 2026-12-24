//! f64 edge sets: powers of ten and their neighbours, notation thresholds, ties on digit 16,
//! all-nines carries, integers near 2^53, subnormals and the largest values, both signs.

fn around(v: f64, ulps: u64) -> impl Iterator<Item = f64> {
    let b = v.to_bits();
    (b.saturating_sub(ulps)..=b.saturating_add(ulps)).map(f64::from_bits)
}

fn both_signs(it: impl Iterator<Item = f64>) -> impl Iterator<Item = f64> {
    it.flat_map(|v| [v, -v])
}

fn parse(s: String) -> f64 {
    s.parse().expect("generated literal")
}

pub fn values() -> impl Iterator<Item = f64> {
    let powers =
        (-330..=310).map(|e| parse(format!("1e{e}"))).filter(|v| v.is_finite() && *v != 0.0);
    let powers = powers.flat_map(|v| around(v, 3));
    let thresholds =
        [1e21, 1e20, 1e-6, 1e-7, 1e15, 1e16, 1e17, 1.0, 0.1, f64::MAX, f64::MIN_POSITIVE, 5e-324]
            .into_iter()
            .flat_map(|v| around(v, 20_000));
    let ties = (-320..=300).flat_map(|e| {
        [
            "1.234567890123455",
            "9.999999999999995",
            "9.999999999999996",
            "9.999999999999994",
            "5.000000000000005",
        ]
        .into_iter()
        .map(move |m| parse(format!("{m}e{e}")))
    });
    let ties = ties.filter(|v| v.is_finite()).flat_map(|v| around(v, 3));
    let ints =
        (0..200_000u64).flat_map(|k| [(1u64 << 53) - k, (1u64 << 53) + 2 * k]).map(|i| i as f64);
    let small_ints = (0..2_000_000u64).map(|i| i as f64);
    let decades = (1..=16u32).flat_map(|e| around(10f64.powi(e as i32) - 1.0, 64));
    let halves = (0..200_000u64).map(|k| 999_999_999_999_000.0 + k as f64 + 0.5);
    let low = (1..200_000u64).map(f64::from_bits);
    let top = (0..200_000u64).map(|k| f64::from_bits(f64::MAX.to_bits() - k));
    let non_finite =
        (0..100_000u64).map(|k| f64::from_bits(0x7ff0_0000_0000_0000 + k * 0x1_0000_0001));
    both_signs(
        powers
            .chain(thresholds)
            .chain(small_ints)
            .chain(decades)
            .chain(ties)
            .chain(ints)
            .chain(halves)
            .chain(low)
            .chain(top),
    )
    .chain(non_finite)
    .chain([f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -0.0])
}
