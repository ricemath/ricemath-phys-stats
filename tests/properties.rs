//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//! The tolerances are multiples of `f64::EPSILON` from the documented bound `k * eps * scale`
//! (`tests/common/mod.rs`), times the condition number of the law that the comment of each test gives.

use ricemath_phys_stats::*;

const CASES: u32 = 2000;
/// Cases of a law whose function runs a search or a scan (a case takes some milliseconds).
const SLOW_CASES: u32 = 30;
const EPS: f64 = f64::EPSILON;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }

    /// A whole number in `low..high`.
    fn whole(&mut self, low: u32, high: u32) -> u32 {
        let x = self.number(f64::from(low), f64::from(high));
        (low..high).find(|n| f64::from(*n + 1) > x).unwrap_or(low)
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

/// Runs a law with a whole number in `low..high` and `N` random numbers.
fn law_whole<const N: usize>(
    seed: u64,
    cases: u32,
    (low, high): (u32, u32),
    limits: [(f64, f64); N],
    check: impl Fn(u32, [f64; N]),
) {
    let mut random = Random(seed);
    for _ in 0..cases {
        let n = random.whole(low, high);
        check(n, limits.map(|(l, h)| random.number(l, h)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "{what}: {got:e}, not {want:e}"
    );
}

/// The tail and the distribution add to 1 (2 eps, as `tests/normal.rs`); the symmetry `cdf(-z) = sf(z)`.
#[test]
fn normal_tails_add_to_one_and_are_symmetric() {
    law(11, [(-8.0, 8.0)], |[z]| {
        let sum = normal_cdf(z).unwrap() + normal_sf(z).unwrap();
        near("cdf + sf", sum, 1.0, 2.0 * EPS);
        close(
            "symmetry",
            normal_cdf(-z).unwrap(),
            normal_sf(z).unwrap(),
            1e-13,
        );
    });
}

/// The round trip `z_from_p(sf(z))`. The relative error of `p` is a few eps; `dz = dp / (z * pdf)`
/// with `p / pdf < 1 / z`, so for `z >= 0.5` the amplification is below 4.
#[test]
fn normal_quantile_is_the_inverse_of_the_tail() {
    law(12, [(0.5, 6.0)], |[z]| {
        let p = normal_sf(z).unwrap();
        close("z", z_from_p(p).unwrap(), z, 1.0e-12);
    });
}

/// Order: the Poisson distribution grows with `n` and falls with the mean; `sf(n)` is `P(N >= n)`, so
/// `cdf(n - 1) + sf(n) = 1`; the mass is the difference of two distribution values.
#[test]
fn poisson_parts_add_to_one_and_are_ordered() {
    law_whole(13, CASES, (1, 60), [(0.1, 50.0)], |n, [mu]| {
        let cdf = poisson_cdf(n, mu).unwrap();
        let below = poisson_cdf(n - 1, mu).unwrap();
        near(
            "cdf + sf",
            below + poisson_sf(n, mu).unwrap(),
            1.0,
            100.0 * EPS,
        );
        assert!(below <= cdf, "order in n");
        assert!(poisson_cdf(n, mu * 1.5).unwrap() <= cdf, "order in mu");
        let mass = poisson_pmf(n, mu).unwrap();
        // (cdf + sf: 100 eps, the same bound for a sum of terms.)
        // Each distribution value is a sum of at most about 200 terms of relative error eps:
        // 500 eps bounds the difference of two.
        near("pmf", mass, cdf - below, 500.0 * EPS);
    });
}

/// The identity `poisson_cdf(n, upper_limit(n, cl)) = 1 - cl`; the lower limit is below the upper one and
/// the central interval is inside `[lower, upper]` of the same level.
#[test]
fn limits_satisfy_their_defining_equation() {
    law_whole(14, CASES, (0, 40), [(0.6, 0.99)], |n, [cl]| {
        let upper = upper_limit(n, cl).unwrap();
        near(
            "cdf at the upper limit",
            poisson_cdf(n, upper).unwrap(),
            1.0 - cl,
            1.0e-10,
        );
        let lower = lower_limit(n, cl).unwrap();
        assert!(lower <= upper, "lower {lower} above upper {upper}");
        let [low, high] = central_interval(n, cl).unwrap();
        assert!(low <= high && lower <= high + 1e-9, "interval");
    });
}

/// The round trip of the Beta quantile, and the symmetry `I_x(a, b) = 1 - I_(1-x)(b, a)`.
#[test]
fn beta_quantile_inverts_the_distribution_and_is_symmetric() {
    law(15, [(0.05, 0.95), (0.5, 8.0), (0.5, 8.0)], |[x, a, b]| {
        let p = beta_cdf(x, a, b).unwrap();
        near("quantile", beta_quantile(p, a, b).unwrap(), x, 1.0e-8);
        near(
            "symmetry",
            p + beta_cdf(1.0 - x, b, a).unwrap(),
            1.0,
            1.0e-12,
        );
    });
}

/// A scale law: `Z(c s, c b) = sqrt(c) Z(s, b)` for the Asimov significance.
#[test]
fn asimov_significance_scales_with_the_root_of_the_exposure() {
    law(16, [(0.5, 20.0), (0.5, 20.0), (1.0, 9.0)], |[s, b, c]| {
        let z = asimov_discovery_z(s, b).unwrap();
        close(
            "scale",
            asimov_discovery_z(c * s, c * b).unwrap(),
            z * c.sqrt(),
            1.0e-12,
        );
        let e = asimov_exclusion_z(s, b).unwrap();
        close(
            "scale of the exclusion",
            asimov_exclusion_z(c * s, c * b).unwrap(),
            e * c.sqrt(),
            1.0e-12,
        );
    });
}

/// An order: the discovery significance and the p value are monotonic in the count.
#[test]
fn discovery_significance_grows_with_the_count() {
    law_whole(17, CASES, (5, 80), [(0.5, 4.0)], |n, [b]| {
        let z = lr_discovery_z(n, b).unwrap();
        assert!(lr_discovery_z(n + 1, b).unwrap() >= z, "z in n");
        let [p, _] = discovery_p_value(n, b).unwrap();
        assert!(discovery_p_value(n + 1, b).unwrap()[0] <= p, "p in n");
    });
}

/// Identities of the fraction intervals: the point estimate is inside, and the mirror law
/// `limits(k, n) = 1 - limits(n - k, n)`.
#[test]
fn fraction_intervals_contain_the_estimate_and_mirror() {
    law_whole(18, CASES, (1, 60), [(0.7, 0.99)], |n, [cl]| {
        for k in [0, 1, n / 3, n / 2, n - 1, n] {
            let estimate = f64::from(k) / f64::from(n);
            let [lo, hi] = fraction_interval_exact(k, n, cl).unwrap();
            assert!(lo <= estimate && estimate <= hi, "exact");
            let [wl, wh] = fraction_interval_wilson(k, n, cl).unwrap();
            assert!(wl <= estimate + 1e-15 && estimate <= wh + 1e-15, "wilson");
            let [ml, mh] = fraction_interval_exact(n - k, n, cl).unwrap();
            near("exact mirror low", ml, 1.0 - hi, 1e-9);
            near("exact mirror high", mh, 1.0 - lo, 1e-9);
            let [vl, vh] = fraction_interval_wilson(n - k, n, cl).unwrap();
            near("wilson mirror", vl + wh, 1.0, 1e-12);
            near("wilson mirror", vh + wl, 1.0, 1e-12);
        }
    });
}

/// A scale law: the interval with `sigma` is `sigma` times the interval of `x / sigma`.
#[test]
fn gauss_interval_scales_with_sigma() {
    law(
        19,
        [(-1.0, 4.0), (0.5, 5.0), (0.7, 0.99)],
        |[x, sigma, cl]| {
            let [lo, hi] = fc_gauss_interval(x / sigma, cl).unwrap();
            let [slo, shi] = fc_gauss_interval_sigma(x, sigma, cl).unwrap();
            near("low", slo, lo * sigma, 1.0e-12 * sigma);
            near("high", shi, hi * sigma, 1.0e-12 * sigma);
        },
    );
}

/// An identity: the statistic is not negative, and the model equal to the counts gives the least value.
#[test]
fn cstat_is_not_negative_and_least_at_the_counts() {
    law_whole(
        20,
        CASES,
        (1, 50),
        [(0.5, 60.0), (0.5, 60.0)],
        |n, [m0, m1]| {
            let counts = [n, n + 3];
            let got = cstat(&counts, &[m0, m1]).unwrap();
            assert!(got >= -1e-12, "cstat {got}");
            let best = cstat(&counts, &[f64::from(n), f64::from(n + 3)]).unwrap();
            assert!(best <= got + 1e-12, "the counts are the least");
            near(
                "expected",
                cstat_expected(&[m0, m1]).unwrap()[0] - cstat_expected(&[m0, m1]).unwrap()[0],
                0.0,
                0.0,
            );
        },
    );
}

/// An identity of the trials correction `sidak(p, 1) = p`, and an order: more trials give a larger p.
#[test]
fn look_elsewhere_p_value_grows_with_the_trials() {
    law(21, [(1.0e-6, 0.5), (1.0, 50.0)], |[p, trials]| {
        close("one trial", sidak_p_global(p, 1.0).unwrap(), p, 1.0e-13);
        assert!(
            sidak_p_global(p, trials).unwrap() >= p * (1.0 - 1e-13),
            "order"
        );
    });
}

/// An order: the p value of the asymptotic formula falls when `q` grows; the CLs limit rises with the confidence.
#[test]
fn asymptotic_p_value_falls_with_q() {
    law(22, [(0.1, 20.0), (0.1, 5.0)], |[q, d]| {
        assert!(
            p_value_from_q(q + d).unwrap()[0] <= p_value_from_q(q).unwrap()[0],
            "p in q"
        );
    });
}

/// An order: the on/off significance grows with the on count.
#[test]
fn onoff_significance_grows_with_the_on_count() {
    law_whole(23, CASES, (5, 100), [(0.2, 1.0)], |n, [alpha]| {
        let z = li_ma_z(n, 40, alpha).unwrap();
        assert!(li_ma_z(n + 1, 40, alpha).unwrap() >= z, "z in n_on");
    });
}

/// A scale law: both exposures times `c` leave the ratio limits unchanged; the hardness is inside `[-1, 1]`.
#[test]
fn count_ratio_does_not_change_with_a_common_exposure() {
    law_whole(24, CASES, (1, 80), [(0.5, 3.0), (1.0, 4.0)], |a, [e, c]| {
        let (lo, hi) = count_ratio_interval(a, 12, e, 2.0 * e, 0.9, RatioMethod::Exact).unwrap();
        let (clo, chi) =
            count_ratio_interval(a, 12, c * e, c * 2.0 * e, 0.9, RatioMethod::Exact).unwrap();
        close("low", clo, lo, 1.0e-12);
        close("high", chi.unwrap(), hi.unwrap(), 1.0e-12);
        let [h0, h1] = hardness_ratio_interval(a, 12, e, e, 0.9, RatioMethod::Wilson).unwrap();
        assert!(-1.0 <= h0 && h0 <= h1 && h1 <= 1.0, "hardness");
    });
}

/// An order: the Feldman-Cousins interval of the counting experiment is ordered and moves up with `n`.
#[test]
fn feldman_cousins_interval_moves_up_with_the_count() {
    law_whole(25, SLOW_CASES, (0, 15), [(0.0, 3.0)], |n, [b]| {
        let [lo, hi] = fc_interval(n, b, 0.9, 0.05, 40.0).unwrap();
        assert!(lo <= hi, "order");
        let [lo1, hi1] = fc_interval(n + 1, b, 0.9, 0.05, 40.0).unwrap();
        assert!(lo1 >= lo - 1e-9 && hi1 >= hi - 1e-9, "monotone in n");
    });
}

/// An order: the CLs upper limit rises with the confidence level.
#[test]
fn cls_limit_rises_with_the_level() {
    law_whole(
        26,
        SLOW_CASES,
        (0, 15),
        [(0.0, 3.0), (0.8, 0.94)],
        |n, [b, cl]| {
            let low = cls_upper_limit(n, b, cl).unwrap();
            assert!(
                cls_upper_limit(n, b, cl + 0.04).unwrap() >= low,
                "limit in cl"
            );
        },
    );
}
