//! Checks of the fixture files themselves: both files hold every function of the plan, each
//! value row has a bound, each error row has none, the oracle values pass their own rows, and
//! the hard cases of `PLAN.md` have rows.

mod common;

use common::Case;
use ricemath_phys_stats::{Error, Float};

const PLAN: [&str; 30] = [
    "asimov_discovery_z",
    "asimov_discovery_z_unc",
    "asimov_exclusion_z",
    "central_interval",
    "cls_expected_limits",
    "cls_from_q",
    "cls_upper_limit",
    "cls_values",
    "discovery_count",
    "discovery_p_value",
    "expected_cls_limit",
    "fc_acceptance",
    "fc_interval",
    "gross_vitells_p_global",
    "li_ma_z",
    "lower_limit",
    "lr_discovery_z",
    "normal_cdf",
    "normal_sf",
    "onoff_profile_b",
    "onoff_q",
    "p_value_from_q",
    "p_value_q_tilde",
    "poisson_cdf",
    "poisson_pmf",
    "poisson_sf",
    "sidak_p_global",
    "trials_factor",
    "upper_limit",
    "z_from_p",
];

/// The oracle values of the case of row `c` (and the stated error of an error row).
fn oracle<T: Float>(all: &[Case], c: &Case) -> Result<Vec<T>, Error> {
    if c.error != "-" {
        return Err(match c.error.strip_prefix("InvalidInput:") {
            Some(n) => Error::InvalidInput {
                name: Box::leak(n.to_string().into_boxed_str()),
                reason: "oracle",
            },
            None => Error::NoValue { reason: "oracle" },
        });
    }
    let rows: Vec<&Case> = all
        .iter()
        .filter(|r| r.function == c.function && r.label == c.label)
        .collect();
    let mut v = vec![T::ZERO; rows.iter().map(|r| r.index + 1).max().unwrap_or(0)];
    for r in rows {
        v[r.index] = T::from_f64(r.o);
    }
    Ok(v)
}

fn check<T: Float>() {
    let (name, cases) = common::cases::<T>().unwrap();
    let mut names: Vec<&str> = cases.iter().map(|c| c.function.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names, PLAN, "{name}");
    for c in &cases {
        if c.error == "-" {
            assert!(c.o.is_finite(), "{name}: {c:?}");
        } else {
            assert!(c.o.is_nan(), "{name}: {c:?}");
            assert!(
                c.error == "NoValue" || c.error.starts_with("InvalidInput:"),
                "{name}: {c:?}"
            );
        }
    }
    // The hard cases: a large count, tiny signals (cancellation of the direct forms), a tiny
    // local p-value, a background uncertainty whose square underflows, a near-zero Li-Ma
    // significance, a profiled background with a huge signal, and the CLs limit of n = 0.
    for (function, label) in [
        ("poisson_pmf", "1000000_1000000.0"),
        ("asimov_discovery_z", "1e-12_1.0"),
        ("asimov_discovery_z_unc", "1.0_1.0_1e-200"),
        ("sidak_p_global", "1e-12_100.0"),
        ("li_ma_z", "10_20_0.5000001"),
        ("onoff_profile_b", "100_1000_10.0_100000000.0"),
        ("lr_discovery_z", "1000_1000.5"),
        ("cls_upper_limit", "0_3.0_0.95"),
        ("fc_interval", "3_3.0_0.9_0.01_15.005"),
        ("z_from_p", "1e-300"),
    ] {
        assert!(
            cases
                .iter()
                .any(|c| c.function == function && c.label == label),
            "{name}: no rows of {function} {label}"
        );
    }
}

/// The oracle values themselves pass the replay of every function (rounded to the type for
/// the f32 file): the bounds hold the rounding of the result, and each label names one case.
#[test]
fn the_oracle_passes_every_row() {
    for function in PLAN {
        let (_, all) = common::cases::<f64>().unwrap();
        common::replay::<f64, _>(function, |c| oracle(&all, c)).unwrap();
        let (_, all) = common::cases::<f32>().unwrap();
        common::replay::<f32, _>(function, |c| oracle(&all, c)).unwrap();
    }
}

#[test]
fn both_files_hold_the_plan() {
    check::<f64>();
    check::<f32>();
}
