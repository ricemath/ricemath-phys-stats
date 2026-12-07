//! Boundary evidence for the comparison mutants of `cls_from_q`, `discovery_count`
//! and `z_from_p` that `docs/mutants/5-float-normal.md` lists as equivalent.

use ricemath_phys_stats::{Error, Float, MAX_COUNT, cls_from_q, normal_cdf, z_from_p};

macro_rules! cls_denominator_boundary_test {
    ($name:ident, $float:ty) => {
        /// Given the statistics `q` next to the point where the `CLs` denominator
        /// `Phi(-sqrt q)` crosses the smallest normal value, when `cls_from_q(q, 0)`
        /// runs, then the side above succeeds, the side below returns `NoValue`, and
        /// no statistic in a window of 2000 units on each side gives a denominator
        /// equal to the smallest normal value.
        #[test]
        fn $name() {
            let zero = <$float>::from(0_u16);
            let denominator = |bits| {
                let q = <$float>::from_bits(bits);
                normal_cdf(zero - Float::sqrt(q)).unwrap()
            };
            let mut above = <$float>::from(1_u16).to_bits();
            let mut below = <$float>::MAX.to_bits();
            assert!(denominator(above) > <$float>::MIN_POSITIVE);
            assert!(denominator(below) < <$float>::MIN_POSITIVE);
            while below - above > 1 {
                let mid = above + (below - above) / 2;
                if denominator(mid) >= <$float>::MIN_POSITIVE {
                    above = mid;
                } else {
                    below = mid;
                }
            }
            assert!(denominator(above) > <$float>::MIN_POSITIVE);
            assert!(denominator(below) < <$float>::MIN_POSITIVE);
            assert!(cls_from_q(<$float>::from_bits(above), zero).is_ok());
            assert!(matches!(
                cls_from_q(<$float>::from_bits(below), zero),
                Err(Error::NoValue { .. })
            ));
            for bits in above - 2000..below + 2000 {
                assert_ne!(
                    denominator(bits).to_bits(),
                    <$float>::MIN_POSITIVE.to_bits(),
                    "statistic bits {bits:#x}"
                );
            }
        }
    };
}

cls_denominator_boundary_test!(cls_denominator_never_equals_min_positive_f64, f64);
cls_denominator_boundary_test!(cls_denominator_never_equals_min_positive_f32, f32);

/// Given the doubling search of `discovery_count` that starts at 1, when the
/// bound is doubled, then no value it takes equals `MAX_COUNT`, so `hi > MAX_COUNT`
/// and `hi >= MAX_COUNT` take the same branch at every step.
#[test]
fn discovery_count_doubling_never_equals_max_count() {
    let mut hi = 1_u32;
    let mut steps = 0_u32;
    while hi <= MAX_COUNT {
        assert_ne!(hi, MAX_COUNT);
        hi *= 2;
        steps += 1;
    }
    assert_eq!(steps, 20);
    assert_ne!(hi, MAX_COUNT);
}

macro_rules! z_from_p_half_test {
    ($name:ident, $float:ty) => {
        /// Given `p` equal to one half and its two neighbours, when `z_from_p` runs,
        /// then one half gives positive zero, the lower neighbour gives a positive
        /// value and the upper neighbour gives a negative value.
        #[test]
        fn $name() {
            let half = <$float>::from(1_u16) / <$float>::from(2_u16);
            assert_eq!(
                z_from_p(half).unwrap().to_bits(),
                <$float>::from(0_u16).to_bits()
            );
            let below = z_from_p(<$float>::from_bits(half.to_bits() - 1)).unwrap();
            let above = z_from_p(<$float>::from_bits(half.to_bits() + 1)).unwrap();
            assert!(below > <$float>::from(0_u16));
            assert!(above < <$float>::from(0_u16));
        }
    };
}

z_from_p_half_test!(z_from_p_at_one_half_f64, f64);
z_from_p_half_test!(z_from_p_at_one_half_f32, f32);
