//! Boundary evidence for the equivalent trials-factor comparison mutant.

use ricemath_phys_stats::{Error, Float, normal_sf, trials_factor};

macro_rules! underflow_boundary_test {
    ($name:ident, $float:ty) => {
        /// Given adjacent statistics at the local-tail underflow boundary, when the
        /// trials factor is evaluated, then the normal tail succeeds with factor one
        /// and the subnormal tail returns the documented error.
        #[test]
        fn $name() {
            let local = |bits| {
                let q = <$float>::from_bits(bits);
                normal_sf(Float::sqrt(q)).unwrap()
            };
            let mut above = <$float>::from(0_u16).to_bits();
            let mut below = <$float>::MAX.to_bits();
            assert!(local(above) > <$float>::MIN_POSITIVE);
            assert!(local(below) < <$float>::MIN_POSITIVE);
            while below - above > 1 {
                let middle = above + (below - above) / 2;
                if local(middle) < <$float>::MIN_POSITIVE {
                    below = middle;
                } else {
                    above = middle;
                }
            }
            // The two adjacent q values skip equality with MIN_POSITIVE.
            assert!(local(above) > <$float>::MIN_POSITIVE);
            assert!(local(below) < <$float>::MIN_POSITIVE);
            let q_above = <$float>::from_bits(above);
            let q_below = <$float>::from_bits(below);
            let factor = trials_factor(q_above, 0.0, q_above).unwrap();
            assert_eq!(factor.to_bits(), <$float>::from(1_u16).to_bits());
            assert_eq!(
                trials_factor(q_below, 0.0, q_below),
                Err(Error::NoValue {
                    reason: "local p-value underflows",
                })
            );
        }
    };
}

underflow_boundary_test!(trials_factor_skips_exact_min_positive_f32, f32);
underflow_boundary_test!(trials_factor_skips_exact_min_positive_f64, f64);
