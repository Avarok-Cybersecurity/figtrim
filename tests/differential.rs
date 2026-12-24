//! Differential tests: figtrim against the published dtoa-short 0.4.0 and 0.3.5 crates,
//! used here only as black-box oracles. The exhaustive f32 run and the large f64 sets live in
//! the `figtrim-oracle` binary; these are the fast, every-`cargo test` subset.

use proptest::prelude::*;

fn ours<V: figtrim::Floating>(v: V) -> (String, Result<(bool, bool), figtrim::Error>) {
    let mut s = String::new();
    let r = figtrim::write(&mut s, v).map(|n| (n.decimal_point, n.scientific));
    (s, r)
}

fn theirs<V: dtoa_short::Floating>(v: V) -> (String, Option<(bool, bool)>) {
    let mut s = String::new();
    let r = dtoa_short::write(&mut s, v).ok().map(|n| (n.decimal_point, n.scientific));
    (s, r)
}

fn v0_3_pair<V: figtrim::v0_3::Floating + dtoa_short_03::Floating>(v: V) -> (String, String) {
    let (mut a, mut b) = (String::new(), String::new());
    let na = figtrim::v0_3::write(&mut a, v).map(|n| (n.decimal_point, n.scientific));
    let nb = dtoa_short_03::write(&mut b, v).map(|n| (n.decimal_point, n.scientific));
    assert_eq!(na, nb);
    (a, b)
}

macro_rules! agree {
    ($v:expr) => {{
        let v = $v;
        let (a, ra) = ours(v);
        let (b, rb) = theirs(v);
        match ra {
            Ok(n) => {
                prop_assert_eq!((a.as_str(), Some(n)), (b.as_str(), rb), "bits {:#x}", v.to_bits())
            }
            Err(e) => {
                prop_assert_eq!(e, figtrim::Error::NonFinite);
                prop_assert!(rb.is_none() && a.is_empty() && b.is_empty());
            }
        }
        let (c, d) = v0_3_pair(v);
        prop_assert_eq!(c, d, "0.3 interface, bits {:#x}", v.to_bits());
    }};
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20_000))]

    #[test]
    fn f32_any_bits(bits in any::<u32>()) {
        agree!(f32::from_bits(bits));
    }

    #[test]
    fn f64_any_bits(bits in any::<u64>()) {
        agree!(f64::from_bits(bits));
    }

    #[test]
    fn f32_css_like(k in -1_000_000i32..1_000_000, d in prop::sample::select(vec![1.0f32, 2.0, 3.0, 7.0, 10.0, 100.0, 1000.0])) {
        agree!(k as f32 / d);
    }

    #[test]
    fn f64_decimal_literals(m in 0u64..10_000_000_000_000_000, e in -330i32..310) {
        agree!(format!("{m}e{e}").parse::<f64>().unwrap());
    }
}
