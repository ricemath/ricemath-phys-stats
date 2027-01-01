//! Each function with a section in `docs/pages/functions.md` is in `docs/validation-report.json`
//! or in `NOT_IN_REPORT` with a reason.

use std::collections::BTreeSet;

/// Documented functions with no reference rows, with the reason. A name here must not be in the
/// report. A function with an error outside the tolerance would be listed with "open fault".
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "fc_gauss_interval_sigma",
        "no reference rows: checked by the property that it scales fc_gauss_interval by sigma",
    ),
    (
        "count_ratio_interval",
        "no report rows: the upper limit may be absent, so the rows are replayed by tests/count_ratio.rs against tests/data/count_ratio.tsv",
    ),
    (
        "hardness_ratio_interval",
        "no report rows: replayed by tests/count_ratio.rs against tests/data/count_ratio.tsv",
    ),
    (
        "beta_cdf_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "beta_quantile_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "fc_gauss_acceptance_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "fc_gauss_interval_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "fc_gauss_interval_sigma_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "fraction_interval_bayes_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "fraction_median_bayes_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "fraction_interval_exact_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "fraction_interval_wilson_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "onoff_p_bi_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "onoff_z_bi_u",
        "no reference rows: the form with uncertainty is checked against Monte Carlo by tests/uncertain_rest.rs",
    ),
    (
        "batch_kernel",
        "helper with no input and no reference rows: it names the active kernel",
    ),
];

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn documented(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|n| n.trim().to_string())
        .collect()
}

fn reported(json: &str) -> BTreeSet<String> {
    json.lines()
        .filter_map(|l| l.split("\"name\":\"").nth(1))
        .filter_map(|r| r.split('"').next())
        .map(str::to_string)
        .collect()
}

fn faults(
    docs: &BTreeSet<String>,
    report: &BTreeSet<String>,
    list: &[(&str, &str)],
) -> Vec<String> {
    let mut out = Vec::new();
    for name in docs {
        let listed = list.iter().find(|(n, _)| n == name);
        match (report.contains(name), listed) {
            (false, None) => out.push(format!("{name}: not in the report, not in NOT_IN_REPORT")),
            (true, Some(_)) => out.push(format!("{name}: in the report and in NOT_IN_REPORT")),
            _ => {}
        }
    }
    for (name, reason) in list {
        if reason.trim().is_empty() {
            out.push(format!("{name}: no reason"));
        }
    }
    out
}

#[test]
fn every_documented_function_is_in_the_report_or_listed_with_a_reason() {
    let docs = documented(&read("docs/pages/functions.md"));
    let report = reported(&read("docs/validation-report.json"));
    assert!(docs.len() >= 40, "{} sections", docs.len());
    let faults = faults(&docs, &report, NOT_IN_REPORT);
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_missing_function_and_a_double_entry_are_faults() {
    let docs: BTreeSet<String> = ["a", "b", "c"].map(String::from).into();
    let report: BTreeSet<String> = ["a", "c"].map(String::from).into();
    let found = faults(&docs, &report, &[("c", "why")]);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().any(|f| f.starts_with("b:")));
    assert!(found.iter().any(|f| f.starts_with("c:")));
    assert!(
        faults(&docs, &report, &[("b", "")])
            .iter()
            .any(|f| f.contains("no reason"))
    );
}
