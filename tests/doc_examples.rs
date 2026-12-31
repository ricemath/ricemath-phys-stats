//! Executable README and guide examples, with checks against the published Markdown.

#[path = "support/number_forms.rs"]
mod number_forms;

use ricemath_phys_stats::Error;

const BASE: &str = "https://github.com/ricemath/ricemath-phys-stats/blob/main/";

#[test]
fn guide_pages_have_sections_and_matching_executable_blocks() {
    // Given guide pages, when checked, then each Rust block matches its executable test.
    let guides = [
        (
            include_str!("../docs/guide/gaussian-p-values-and-significances.md"),
            "gaussian_p_values_and_significances_block_1",
        ),
        (
            include_str!("../docs/guide/poisson-probabilities-and-confidence-limits.md"),
            "poisson_probabilities_and_confidence_limits_block_1",
        ),
        (
            include_str!("../docs/guide/asimov-discovery-and-exclusion-significance.md"),
            "asimov_discovery_and_exclusion_significance_block_1",
        ),
        (
            include_str!("../docs/guide/observed-count-significance.md"),
            "observed_count_significance_block_1",
        ),
        (
            include_str!("../docs/guide/asymptotic-profile-likelihood-p-values.md"),
            "asymptotic_profile_likelihood_p_values_block_1",
        ),
        (
            include_str!("../docs/guide/cls-signal-limits-and-expected-bands.md"),
            "cls_signal_limits_and_expected_bands_block_1",
        ),
        (
            include_str!("../docs/guide/feldman-cousins-poisson-intervals.md"),
            "feldman_cousins_poisson_intervals_block_1",
        ),
        (
            include_str!("../docs/guide/li-ma-on-off-profile-likelihood.md"),
            "li_ma_on_off_profile_likelihood_block_1",
        ),
        (
            include_str!("../docs/guide/look-elsewhere-global-p-values.md"),
            "look_elsewhere_global_p_values_block_1",
        ),
    ];
    let source = include_str!("doc_examples.rs");
    for (page, test_name) in guides {
        assert!(page.lines().count() <= 70, "{test_name}: page too long");
        for heading in "Compute;Inputs;Handle errors;Accuracy;Pitfalls;Related".split(';') {
            assert!(
                page.contains(&format!("## {heading}")),
                "{test_name}: {heading}"
            );
        }
        assert_eq!(page.matches("```rust\n").count(), 1);
        let (_, block) = page.split_once("```rust\n").unwrap_or_default();
        let (body, _) = block.split_once("```").unwrap_or_default();
        assert_ne!(body, "");
        let (_, test) = source
            .split_once(&format!("fn {test_name}()"))
            .unwrap_or_default();
        let (_, test) = test.split_once('{').unwrap_or_default();
        let (test, _) = test.split_once("\n}").unwrap_or_default();
        let compact = |text: &str| text.split_whitespace().collect::<String>();
        assert_eq!(compact(body), compact(test), "{test_name}: block drift");
    }
}

// Each example of the README has a copy below. The copy writes what `println!` would print
// into a `String`, so that the test can compare it with the output block of the README.
fn ex_normal_sf() -> Result<String, Error> {
    use ricemath_phys_stats::normal_sf;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let q = normal_sf(1.96_f64)?;
    println!("{q:.6}");
    Ok(out)
}

fn ex_normal_cdf() -> Result<String, Error> {
    use ricemath_phys_stats::normal_cdf;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let p = normal_cdf(1.96_f64)?;
    println!("{p:.6}");
    Ok(out)
}

fn ex_z_from_p() -> Result<String, Error> {
    use ricemath_phys_stats::z_from_p;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let z = z_from_p(0.025_f64)?;
    println!("{z:.4}");
    Ok(out)
}

fn ex_poisson_pmf() -> Result<String, Error> {
    use ricemath_phys_stats::poisson_pmf;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let p = poisson_pmf(3, 2.5_f64)?;
    println!("{p:.6}");
    Ok(out)
}

fn ex_poisson_cdf() -> Result<String, Error> {
    use ricemath_phys_stats::poisson_cdf;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let p = poisson_cdf(3, 2.5_f64)?;
    println!("{p:.6}");
    Ok(out)
}

fn ex_poisson_sf() -> Result<String, Error> {
    use ricemath_phys_stats::poisson_sf;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let p = poisson_sf(3, 2.5_f64)?;
    println!("{p:.6}");
    Ok(out)
}

fn ex_upper_limit() -> Result<String, Error> {
    use ricemath_phys_stats::upper_limit;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let limit = upper_limit(3, 0.9_f64)?;
    println!("{limit:.4}");
    Ok(out)
}

fn ex_lower_limit() -> Result<String, Error> {
    use ricemath_phys_stats::lower_limit;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let limit = lower_limit(3, 0.9_f64)?;
    println!("{limit:.4}");
    Ok(out)
}

fn ex_central_interval() -> Result<String, Error> {
    use ricemath_phys_stats::central_interval;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let range = central_interval(3, 0.9_f64)?;
    println!("{range:.4?}");
    Ok(out)
}

fn ex_asimov_discovery_z() -> Result<String, Error> {
    use ricemath_phys_stats::asimov_discovery_z;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let z = asimov_discovery_z(10.0_f64, 100.0)?;
    println!("{z:.4}");
    Ok(out)
}

fn ex_asimov_discovery_z_unc() -> Result<String, Error> {
    use ricemath_phys_stats::asimov_discovery_z_unc;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let z = asimov_discovery_z_unc(10.0_f64, 100.0, 10.0)?;
    println!("{z:.4}");
    Ok(out)
}

fn ex_asimov_exclusion_z() -> Result<String, Error> {
    use ricemath_phys_stats::asimov_exclusion_z;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let z = asimov_exclusion_z(10.0_f64, 100.0)?;
    println!("{z:.4}");
    Ok(out)
}

fn ex_discovery_p_value() -> Result<String, Error> {
    use ricemath_phys_stats::discovery_p_value;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let [p, z] = discovery_p_value(12, 4.0_f64)?;
    println!("p = {p:.6}, z = {z:.4}");
    Ok(out)
}

fn ex_lr_discovery_z() -> Result<String, Error> {
    use ricemath_phys_stats::lr_discovery_z;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let z = lr_discovery_z(12, 4.0_f64)?;
    println!("{z:.4}");
    Ok(out)
}

fn ex_discovery_count() -> Result<String, Error> {
    use ricemath_phys_stats::discovery_count;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let n = discovery_count(4.0_f64, 3.0)?;
    println!("{n}");
    Ok(out)
}

fn ex_cls_values() -> Result<String, Error> {
    use ricemath_phys_stats::cls_values;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let values = cls_values(3, 2.0_f64, 3.0)?;
    println!("{values:.4?}");
    Ok(out)
}

fn ex_cls_upper_limit() -> Result<String, Error> {
    use ricemath_phys_stats::cls_upper_limit;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let limit = cls_upper_limit(3, 2.0_f64, 0.9)?;
    println!("{limit:.4}");
    Ok(out)
}

fn ex_cls_expected_limits() -> Result<String, Error> {
    use ricemath_phys_stats::cls_expected_limits;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let limits = cls_expected_limits(2.0_f64, 0.9)?;
    println!("{limits:.4?}");
    Ok(out)
}

fn ex_fc_acceptance() -> Result<String, Error> {
    use ricemath_phys_stats::fc_acceptance;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let range = fc_acceptance(2.0_f64, 1.0, 0.9)?;
    println!("{range:?}");
    Ok(out)
}

fn ex_fc_interval() -> Result<String, Error> {
    use ricemath_phys_stats::fc_interval;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let range = fc_interval(3, 1.0_f64, 0.9, 0.1, 15.0)?;
    println!("{range:.4?}");
    Ok(out)
}

fn ex_p_value_from_q() -> Result<String, Error> {
    use ricemath_phys_stats::p_value_from_q;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let [p, z] = p_value_from_q(4.0_f64)?;
    println!("p = {p:.6}, z = {z:.4}");
    Ok(out)
}

fn ex_p_value_q_tilde() -> Result<String, Error> {
    use ricemath_phys_stats::p_value_q_tilde;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let [p, z] = p_value_q_tilde(4.0_f64, 1.0)?;
    println!("p = {p:.6}, z = {z:.4}");
    Ok(out)
}

fn ex_cls_from_q() -> Result<String, Error> {
    use ricemath_phys_stats::cls_from_q;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let cls = cls_from_q(4.0_f64, 4.0)?;
    println!("{cls:.6}");
    Ok(out)
}

fn ex_expected_cls_limit() -> Result<String, Error> {
    use ricemath_phys_stats::expected_cls_limit;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let limit = expected_cls_limit(2.0_f64, 0.9, 0.0)?;
    println!("{limit:.4}");
    Ok(out)
}

fn ex_li_ma_z() -> Result<String, Error> {
    use ricemath_phys_stats::li_ma_z;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let z = li_ma_z(15, 40, 0.25_f64)?;
    println!("{z:.4}");
    Ok(out)
}

fn ex_onoff_profile_b() -> Result<String, Error> {
    use ricemath_phys_stats::onoff_profile_b;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let b = onoff_profile_b(15, 40, 4.0_f64, 2.0)?;
    println!("{b:.4}");
    Ok(out)
}

fn ex_onoff_q() -> Result<String, Error> {
    use ricemath_phys_stats::onoff_q;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let q = onoff_q(15, 40, 4.0_f64, 2.0)?;
    println!("{q:.4}");
    Ok(out)
}

fn ex_beta_cdf() -> Result<String, Error> {
    use ricemath_phys_stats::beta_cdf;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let v = beta_cdf(0.5_f64, 3.0, 1.0)?;
    println!("{v:.4}");
    Ok(out)
}

fn ex_beta_quantile() -> Result<String, Error> {
    use ricemath_phys_stats::beta_quantile;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let x = beta_quantile(0.25_f64, 1.0, 1.0)?;
    println!("{x:.4}");
    Ok(out)
}

fn ex_fraction_interval_bayes() -> Result<String, Error> {
    use ricemath_phys_stats::fraction_interval_bayes;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let cl = 0.683_f64;
    let [low, high] = fraction_interval_bayes(3, 10, cl, 1.0, 1.0)?;
    println!("{low:.3} {high:.3}");
    Ok(out)
}

fn ex_fraction_median_bayes() -> Result<String, Error> {
    use ricemath_phys_stats::fraction_median_bayes;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let m = fraction_median_bayes(0, 10, 1.0_f64, 1.0)?;
    println!("{m:.4}");
    Ok(out)
}

fn ex_fraction_interval_exact() -> Result<String, Error> {
    use ricemath_phys_stats::fraction_interval_exact;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let [low, high] = fraction_interval_exact(3, 10, 0.95_f64)?;
    println!("{low:.4} {high:.4}");
    Ok(out)
}

fn ex_fraction_interval_wilson() -> Result<String, Error> {
    use ricemath_phys_stats::fraction_interval_wilson;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let [low, high] = fraction_interval_wilson(3, 10, 0.95_f64)?;
    println!("{low:.4} {high:.4}");
    Ok(out)
}

fn ex_count_ratio_interval() -> Result<String, Error> {
    use ricemath_phys_stats::RatioMethod;
    use ricemath_phys_stats::count_ratio_interval;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let m = RatioMethod::Exact;
    let (low, high) = count_ratio_interval(5, 2, 1.0_f64, 1.0, 0.9, m)?;
    println!("{low:.3} {:.3}", high.unwrap_or(f64::NAN));
    Ok(out)
}

fn ex_hardness_ratio_interval() -> Result<String, Error> {
    use ricemath_phys_stats::RatioMethod;
    use ricemath_phys_stats::hardness_ratio_interval;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let m = RatioMethod::Exact;
    let [lo, hi] = hardness_ratio_interval(5, 2, 1.0_f64, 1.0, 0.9, m)?;
    println!("{lo:.3} {hi:.3}");
    Ok(out)
}

fn ex_cash() -> Result<String, Error> {
    use ricemath_phys_stats::cash;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let c = cash(&[3, 0, 5], &[2.0_f64, 1.0, 4.0])?;
    println!("{c:.4}");
    Ok(out)
}

fn ex_cstat() -> Result<String, Error> {
    use ricemath_phys_stats::cstat;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let c = cstat(&[3, 0, 5], &[2.0_f64, 1.0, 4.0])?;
    println!("{c:.4}");
    Ok(out)
}

fn ex_cstat_expected() -> Result<String, Error> {
    use ricemath_phys_stats::cstat_expected;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let [mean, variance] = cstat_expected(&[10000.0_f64])?;
    println!("{mean:.3} {variance:.3}");
    Ok(out)
}

fn ex_wstat() -> Result<String, Error> {
    use ricemath_phys_stats::wstat;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let w = wstat(&[15], &[40], 4.0_f64, &[2.0])?;
    println!("{w:.4}");
    Ok(out)
}

fn ex_gross_vitells_p_global() -> Result<String, Error> {
    use ricemath_phys_stats::gross_vitells_p_global;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let p = gross_vitells_p_global(25.0_f64, 2.0, 1.0)?;
    println!("{p:.8}");
    Ok(out)
}

fn ex_trials_factor() -> Result<String, Error> {
    use ricemath_phys_stats::trials_factor;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let t = trials_factor(25.0_f64, 2.0, 1.0)?;
    println!("{t:.4}");
    Ok(out)
}

fn ex_sidak_p_global() -> Result<String, Error> {
    use ricemath_phys_stats::sidak_p_global;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let p = sidak_p_global(0.01_f64, 100.0)?;
    println!("{p:.6}");
    Ok(out)
}

fn ex_quick_start_1() -> Result<String, Error> {
    use ricemath_phys_stats::{Error, discovery_p_value};
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let [p, z] = discovery_p_value(12, 4.0_f64)?;
    println!("p = {p:.6}, z = {z:.3}");
    Ok(out)
}

fn ex_quick_start_2() -> Result<String, Error> {
    use ricemath_phys_stats::normal_sf;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    match normal_sf(f64::NAN) {
        Ok(q) => println!("{q}"),
        Err(e) => println!("error: {e}"),
    }
    Ok(out)
}

fn ex_fc_gauss_acceptance() -> Result<String, Error> {
    use ricemath_phys_stats::fc_gauss_acceptance;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let r = fc_gauss_acceptance(10.0_f64, 0.9)?;
    println!("{r:?}");
    Ok(out)
}

fn ex_fc_gauss_interval() -> Result<String, Error> {
    use ricemath_phys_stats::fc_gauss_interval;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let r = fc_gauss_interval(1.0_f64, 0.9)?;
    println!("{r:?}");
    Ok(out)
}

fn ex_fc_gauss_interval_sigma() -> Result<String, Error> {
    use ricemath_phys_stats::fc_gauss_interval_sigma;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let r = fc_gauss_interval_sigma(2.0_f64, 2.0, 0.9)?;
    println!("{r:?}");
    Ok(out)
}

fn ex_onoff_p_bi() -> Result<String, Error> {
    use ricemath_phys_stats::onoff_p_bi;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let r = onoff_p_bi(10, 5, 2.0_f64)?;
    println!("{r:.4}");
    Ok(out)
}

fn ex_onoff_z_bi() -> Result<String, Error> {
    use ricemath_phys_stats::onoff_z_bi;
    let mut out = String::new();
    macro_rules! println {
        ($($t:tt)*) => {{
            use core::fmt::Write;
            writeln!(out, $($t)*).map_err(|_| Error::NoValue { reason: "write failed" })?;
        }};
    }
    let r = onoff_z_bi(10, 5, 2.0_f64)?;
    println!("{r:.4}");
    Ok(out)
}

type Example = fn() -> Result<String, Error>;

const EXAMPLES: [(&str, Example); 49] = [
    ("normal_sf", ex_normal_sf),
    ("normal_cdf", ex_normal_cdf),
    ("z_from_p", ex_z_from_p),
    ("poisson_pmf", ex_poisson_pmf),
    ("poisson_cdf", ex_poisson_cdf),
    ("poisson_sf", ex_poisson_sf),
    ("upper_limit", ex_upper_limit),
    ("lower_limit", ex_lower_limit),
    ("central_interval", ex_central_interval),
    ("asimov_discovery_z", ex_asimov_discovery_z),
    ("asimov_discovery_z_unc", ex_asimov_discovery_z_unc),
    ("asimov_exclusion_z", ex_asimov_exclusion_z),
    ("discovery_p_value", ex_discovery_p_value),
    ("lr_discovery_z", ex_lr_discovery_z),
    ("discovery_count", ex_discovery_count),
    ("cls_values", ex_cls_values),
    ("cls_upper_limit", ex_cls_upper_limit),
    ("cls_expected_limits", ex_cls_expected_limits),
    ("fc_acceptance", ex_fc_acceptance),
    ("fc_interval", ex_fc_interval),
    ("p_value_from_q", ex_p_value_from_q),
    ("p_value_q_tilde", ex_p_value_q_tilde),
    ("cls_from_q", ex_cls_from_q),
    ("expected_cls_limit", ex_expected_cls_limit),
    ("li_ma_z", ex_li_ma_z),
    ("onoff_profile_b", ex_onoff_profile_b),
    ("onoff_q", ex_onoff_q),
    ("beta_cdf", ex_beta_cdf),
    ("beta_quantile", ex_beta_quantile),
    ("fraction_interval_bayes", ex_fraction_interval_bayes),
    ("fraction_median_bayes", ex_fraction_median_bayes),
    ("fraction_interval_exact", ex_fraction_interval_exact),
    ("fraction_interval_wilson", ex_fraction_interval_wilson),
    ("count_ratio_interval", ex_count_ratio_interval),
    ("hardness_ratio_interval", ex_hardness_ratio_interval),
    ("cash", ex_cash),
    ("cstat", ex_cstat),
    ("cstat_expected", ex_cstat_expected),
    ("wstat", ex_wstat),
    ("gross_vitells_p_global", ex_gross_vitells_p_global),
    ("trials_factor", ex_trials_factor),
    ("sidak_p_global", ex_sidak_p_global),
    ("fc_gauss_acceptance", ex_fc_gauss_acceptance),
    ("fc_gauss_interval", ex_fc_gauss_interval),
    ("fc_gauss_interval_sigma", ex_fc_gauss_interval_sigma),
    ("onoff_p_bi", ex_onoff_p_bi),
    ("onoff_z_bi", ex_onoff_z_bi),
    ("quick_start_1", ex_quick_start_1),
    ("quick_start_2", ex_quick_start_2),
];

/// Returns the fenced blocks of a text as (language, lines), with the list indent removed.
fn fenced_blocks(text: &str) -> Vec<(String, Vec<String>)> {
    let mut blocks = Vec::new();
    let mut open: Option<(String, Vec<String>)> = None;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(lang) = trimmed.strip_prefix("```") {
            match open.take() {
                Some(done) => blocks.push(done),
                None => open = Some((lang.to_string(), Vec::new())),
            }
        } else if let Some((_, lines)) = open.as_mut() {
            lines.push(trimmed.to_string());
        }
    }
    blocks
}

/// Returns the (rust block, text block) pairs of a README part.
fn example_pairs(part: &str) -> Vec<(Vec<String>, Vec<String>)> {
    let blocks = fenced_blocks(part);
    let mut pairs = Vec::new();
    for window in blocks.windows(2) {
        if let [(first, code), (second, printed)] = window {
            if first == "rust" && second == "text" {
                pairs.push((code.clone(), printed.clone()));
            }
        }
    }
    pairs
}

#[test]
fn readme_examples_run_and_print_the_text_below_them() -> Result<(), Error> {
    // Given each example block of the README, when its tested copy runs, then it prints the block after it.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let quick = readme
        .split_once("\n## Quick start")
        .and_then(|(_, rest)| rest.split_once("\n## Functions"))
        .map_or("", |(part, _)| part);
    let quick_pairs = example_pairs(quick);
    assert_eq!(quick_pairs.len(), 2, "two quick start programs");
    for (name, run) in EXAMPLES {
        let pair = if let Some(number) = name.strip_prefix("quick_start_") {
            let index = number.parse::<usize>().unwrap_or(0).saturating_sub(1);
            quick_pairs.get(index).cloned().unwrap_or_default()
        } else {
            let heading = format!("\n### `{name}`\n");
            let part = readme
                .split_once(heading.as_str())
                .map_or("", |(_, rest)| rest.split("\n##").next().unwrap_or(""));
            let mut pairs = example_pairs(part);
            assert_eq!(pairs.len(), 1, "{name}: one example");
            pairs.pop().unwrap_or_default()
        };
        let (code, printed) = pair;
        assert!(
            !code.is_empty() && !printed.is_empty(),
            "{name}: empty example"
        );
        let (_, copy) = source
            .split_once(format!("fn ex_{name}()").as_str())
            .unwrap_or_default();
        let copy = copy.split_once("\n}\n").map_or("", |(body, _)| body);
        for line in code.iter().filter(|line| {
            !line.is_empty() && !line.starts_with("fn main") && *line != "}" && *line != "Ok(())"
        }) {
            assert!(
                copy.lines().any(|copy_line| copy_line.trim() == line),
                "{name}: the tested copy lacks {line:?}"
            );
        }
        let got = run()?;
        assert_eq!(
            got,
            printed.join("\n") + "\n",
            "{name}: printed text differs"
        );
    }
    Ok(())
}

#[test]
fn readme_has_a_full_section_for_every_root_function() {
    // Given the root re-exports, when the README is read, then each function has all the parts of a section.
    let readme = include_str!("../README.md");
    let generated = number_forms::generated_names();
    let mut count = 0;
    for tail in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let line = tail.split(';').next().unwrap_or_default();
        if !line.contains("error::") && !line.contains("float::") {
            if let Some((_, names)) = line.split_once('{') {
                for name in names
                    .trim_end_matches('}')
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                {
                    if matches!(name, "ExactNumber" | "Fraction") || generated.contains(name) {
                        continue;
                    }
                    count += 1;
                    let heading = format!("\n### `{name}`\n");
                    let (_, rest) = readme.split_once(heading.as_str()).unwrap_or_default();
                    let section = rest.split("\n##").next().unwrap_or_default();
                    assert!(!section.is_empty(), "missing section: {name}");
                    assert!(
                        readme.contains(&format!("](#{name})")),
                        "{name}: no index link"
                    );
                    for label in [
                        "- **In plain words:** ",
                        "- **Call:**",
                        "- **Inputs:**",
                        "  - `",
                        "- **Result:** type ",
                        "- **Errors:**",
                        "- **Example:**",
                        "- **Method:** ",
                    ] {
                        assert!(section.contains(label), "{name}: no {label:?}");
                    }
                    assert!(
                        section.contains(&format!("pub fn {name}")),
                        "{name}: no signature"
                    );
                }
            }
        }
    }
    assert_eq!(count, 47);
}

fn quoted_values(text: &str) -> impl Iterator<Item = &str> {
    text.split('"').skip(1).step_by(2)
}

#[test]
fn package_and_repository_metadata_fit_search_limits() {
    // Given package metadata, when indexed, then descriptions and search terms fit the limits.
    assert!(env!("CARGO_PKG_DESCRIPTION").chars().count() <= 200);
    let cargo = include_str!("../Cargo.toml");
    let keyword_line = cargo.lines().find(|line| line.starts_with("keywords ="));
    let keywords: Vec<_> = quoted_values(keyword_line.unwrap_or_default()).collect();
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    assert!(keywords.iter().all(|word| *word == word.to_lowercase()));
    let category_line = cargo.lines().find(|line| line.starts_with("categories ="));
    let categories: Vec<_> = quoted_values(category_line.unwrap_or_default()).collect();
    assert_ne!(categories, Vec::<&str>::new());
    assert!(
        categories
            .iter()
            .all(|category| matches!(*category, "science" | "mathematics" | "no-std"))
    );
    let metadata = include_str!("../docs/metadata.toml");
    let description = metadata.lines().next().unwrap_or_default();
    let description = quoted_values(description).next().unwrap_or_default();
    assert!(!description.is_empty() && description.chars().count() <= 350);
    let (_, topics) = metadata.split_once("topics = [").unwrap_or_default();
    let (topics, _) = topics.split_once(']').unwrap_or_default();
    let topics: Vec<_> = quoted_values(topics).collect();
    assert!(!topics.is_empty() && topics.len() <= 20);
    assert!(topics.iter().all(|topic| {
        !topic.is_empty()
            && topic
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }));
    let (_, phrases) = metadata
        .split_once("search_phrases = [")
        .unwrap_or_default();
    let (phrases, _) = phrases.split_once(']').unwrap_or_default();
    let phrases: Vec<_> = quoted_values(phrases).collect();
    assert!((10..=20).contains(&phrases.len()));
    assert!(phrases.iter().all(|phrase| !phrase.is_empty()));
}

#[test]
fn gaussian_p_values_and_significances_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, normal_cdf, normal_sf, z_from_p};

    let z = 5.0_f64; // Gaussian standard deviations; one-sided.
    let p = normal_sf(z)?;
    let cdf = normal_cdf(z)?;
    let recovered_z = z_from_p(p)?;
    println!("Z={z} sigma, p={p}, Phi(Z)={cdf}, recovered Z={recovered_z} sigma");
    assert!(p > 0.0 && p < 0.5);
    assert!(recovered_z > 0.0);
    Ok::<(), Error>(())
}

#[test]
fn poisson_probabilities_and_confidence_limits_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, central_interval, lower_limit, poisson_cdf};
    use ricemath_phys_stats::{poisson_pmf, poisson_sf, upper_limit};

    let n = 3; // Observed events.
    let mu = 2.0_f64; // Expected events.
    let cl = 0.9; // Fractional confidence level.
    let pmf = poisson_pmf(n, mu)?;
    let cdf = poisson_cdf(n, mu)?;
    let sf = poisson_sf(n, mu)?;
    let lower = lower_limit(n, cl)?;
    let upper = upper_limit(n, cl)?;
    let [lo, hi] = central_interval(n, cl)?;
    println!("P(N=n)={pmf}, P(N<=n)={cdf}, P(N>=n)={sf}");
    println!("One-sided bounds: {lower}, {upper}; central: [{lo}, {hi}] expected events");
    assert!(pmf > 0.0 && pmf <= cdf && pmf <= sf);
    assert!(lo < lower && lower < upper && upper < hi);
    Ok::<(), Error>(())
}

#[test]
fn asimov_discovery_and_exclusion_significance_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::asimov_exclusion_z;
    use ricemath_phys_stats::{Error, asimov_discovery_z, asimov_discovery_z_unc};

    let s = 5.0_f64; // Expected signal events.
    let b = 10.0; // Expected background events.
    let sigma_b = 1.0; // Absolute background uncertainty in events.
    let discovery = asimov_discovery_z(s, b)?;
    let uncertain = asimov_discovery_z_unc(s, b, sigma_b)?;
    let exclusion = asimov_exclusion_z(s, b)?;
    println!("Discovery={discovery} sigma; with uncertainty={uncertain} sigma");
    println!("Exclusion={exclusion} sigma");
    assert!(discovery > exclusion && exclusion > 0.0);
    assert!(uncertain < discovery);
    Ok::<(), Error>(())
}

#[test]
fn observed_count_significance_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, discovery_count, discovery_p_value};
    use ricemath_phys_stats::{lr_discovery_z, normal_sf, poisson_sf};

    let n = 10; // Observed events.
    let b = 3.2_f64; // Expected background events.
    let target_z = 5.0; // One-sided Gaussian standard deviations.
    let [p, z] = discovery_p_value(n, b)?;
    let lr_z = lr_discovery_z(n, b)?;
    let threshold = discovery_count(b, target_z)?;
    println!("Exact p={p}, Z={z} sigma; likelihood-ratio Z={lr_z} sigma");
    println!("Target Z={target_z} sigma requires {threshold} observed events");
    let target_p = normal_sf(target_z)?;
    assert!(poisson_sf(threshold, b)? <= target_p);
    assert!(poisson_sf(threshold - 1, b)? > target_p);
    Ok::<(), Error>(())
}

#[test]
fn guide_documented_edge_inputs() -> Result<(), Error> {
    // Given documented edge inputs, when evaluated, then results and errors match the guides.
    use ricemath_phys_stats::{Error, asimov_discovery_z, asimov_discovery_z_unc};
    use ricemath_phys_stats::{discovery_p_value, lower_limit, lr_discovery_z};
    use ricemath_phys_stats::{normal_sf, poisson_pmf, poisson_sf, z_from_p};

    for p in [0.0_f32, 1.0, f32::MIN_POSITIVE / 2.0] {
        assert!(matches!(z_from_p(p), Err(Error::InvalidInput { .. })));
    }
    assert!(matches!(
        discovery_p_value(0, 3.2_f64),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert!(matches!(
        asimov_discovery_z(1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert_eq!(normal_sf(f64::INFINITY)?.to_bits(), 0.0_f64.to_bits());
    assert_eq!(lower_limit(0, 0.9_f64)?.to_bits(), 0.0_f64.to_bits());
    assert_eq!(poisson_pmf(0, 0.0_f32)?.to_bits(), 1.0_f32.to_bits());
    assert_eq!(poisson_sf(1, 0.0_f32)?.to_bits(), 0.0_f32.to_bits());
    assert!(lr_discovery_z(0, 3.2_f64)? < 0.0);
    assert_eq!(
        asimov_discovery_z_unc(5.0_f32, 10.0, 0.0)?.to_bits(),
        asimov_discovery_z(5.0_f32, 10.0)?.to_bits()
    );
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve_and_index_covers_tasks() -> Result<(), std::io::Error> {
    // Given README tasks, when followed through the index, then every guide and local link exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    for tail in readme.split("](docs/guide/").skip(1) {
        let (target, _) = tail.split_once(')').unwrap_or_default();
        assert!(target == "index.md" || index.contains(&format!("]({target})")));
    }
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for path in pages {
        let page = std::fs::read_to_string(&path)?;
        let is_readme = path.file_name().is_some_and(|name| name == "README.md");
        for tail in page.split("](").skip(1) {
            let (target, _) = tail.split_once(')').unwrap_or_default();
            assert!(!target.is_empty(), "empty link in {}", path.display());
            if is_readme {
                // The README is the crates.io page: its links are absolute or inside the page.
                if target.starts_with('#') || target.starts_with("https://justanyone.com") {
                    continue;
                }
                if target.ends_with("/issues") {
                    continue;
                }
                let local = target.strip_prefix(BASE).unwrap_or_default();
                assert!(!local.is_empty(), "README link is not absolute: {target}");
                let (file, _) = local.split_once('#').unwrap_or((local, ""));
                assert!(
                    root.join(file).exists(),
                    "README link target missing: {target}"
                );
                continue;
            }
            assert!(!target.contains("://"), "external link: {target}");
            let (file, _) = target.split_once('#').unwrap_or((target, ""));
            let parent = path.parent().unwrap_or(root);
            assert!(parent.join(file).exists(), "{}: {target}", path.display());
            assert!(parent.join(file).canonicalize()?.starts_with(root));
        }
    }
    Ok(())
}

#[test]
fn asymptotic_profile_likelihood_p_values_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, cls_from_q, expected_cls_limit};
    use ricemath_phys_stats::{p_value_from_q, p_value_q_tilde};
    let (q, q_asimov) = (4.0_f64, 4.0); // Observed and Asimov statistics.
    let [p, z] = p_value_from_q(q)?;
    let [p_tilde, z_tilde] = p_value_q_tilde(q, 1.0)?; // mu / sigma = 1.
    let cls = cls_from_q(q, q_asimov)?;
    let sigma = 2.0; // Signal-estimator standard deviation in expected events.
    let minus_one = expected_cls_limit(sigma, 0.9, -1.0)?;
    let median = expected_cls_limit(sigma, 0.9, 0.0)?;
    let plus_one = expected_cls_limit(sigma, 0.9, 1.0)?;
    assert!(p_tilde < p && z_tilde > z && cls > p);
    assert!(minus_one < median && median < plus_one);
    Ok::<(), Error>(())
}

#[test]
fn cls_signal_limits_and_expected_bands_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, cls_expected_limits, cls_upper_limit, cls_values};
    let (n, b, cl) = (3, 2.0_f64, 0.9); // Count, background mean, confidence level.
    let upper = cls_upper_limit(n, b, cl)?;
    let [signal_background, background, ratio] = cls_values(n, upper, b)?;
    let [minus_two, minus_one, median, plus_one, plus_two] = cls_expected_limits(b, cl)?;
    assert!((signal_background / background - (1.0 - cl)).abs() <= 32.0 * f64::EPSILON);
    assert!(ratio > 0.0 && ratio < 1.0);
    assert!(minus_two <= minus_one && minus_one <= median);
    assert!(median <= plus_one && plus_one <= plus_two);
    Ok::<(), Error>(())
}

#[test]
fn feldman_cousins_poisson_intervals_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, fc_acceptance, fc_interval};
    let (n, b, cl) = (3, 1.0_f64, 0.9); // Count, background mean, confidence level.
    let (step, mu_max) = (0.1, 15.0); // Grid spacing and end in expected signal events.
    let [lo, hi] = fc_interval(n, b, cl, step, mu_max)?;
    let [n_low, n_high] = fc_acceptance(hi, b, cl)?;
    assert!(lo <= hi && hi < mu_max);
    assert!(n_low <= n && n <= n_high);
    Ok::<(), Error>(())
}

#[test]
fn li_ma_on_off_profile_likelihood_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, li_ma_z, onoff_profile_b, onoff_q};
    let (n_on, n_off) = (15, 40); // Observed source and background counts.
    let alpha = 0.25_f64; // Scales the off-region mean to on-region background.
    let tau = 1.0 / alpha; // Off-region mean = tau * on-region background.
    let s = 5.0; // Proposed expected on-region signal events.
    let z = li_ma_z(n_on, n_off, alpha)?;
    let b = onoff_profile_b(n_on, n_off, tau, s)?;
    let q = onoff_q(n_on, n_off, tau, s)?;
    let q_zero = onoff_q(n_on, n_off, tau, 0.0)?;
    assert!(z > 0.0 && b > 0.0 && q >= 0.0);
    assert!((z * z - q_zero).abs() <= 64.0 * f64::EPSILON * q_zero);
    Ok::<(), Error>(())
}

#[test]
fn look_elsewhere_global_p_values_block_1() -> Result<(), Error> {
    use ricemath_phys_stats::{Error, gross_vitells_p_global, p_value_from_q};
    use ricemath_phys_stats::{sidak_p_global, trials_factor};
    let q = 25.0_f64; // Dimensionless local test statistic, not Z.
    let (n_ref, q_ref) = (2.0, 1.0); // Expected up-crossings and reference level.
    let [p_local, _] = p_value_from_q(q)?;
    let bound = gross_vitells_p_global(q, n_ref, q_ref)?;
    let factor = trials_factor(q, n_ref, q_ref)?;
    let independent = sidak_p_global(p_local, 100.0)?;
    assert!(bound >= p_local && factor >= 1.0);
    assert!(independent >= p_local && independent <= 1.0);
    Ok::<(), Error>(())
}
