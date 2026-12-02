//! Executable README and guide examples, with checks against the published Markdown.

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

#[test]
fn readme_block_1() -> Result<(), ricemath_phys_stats::Error> {
    use ricemath_phys_stats::{Error, discovery_p_value, normal_sf, upper_limit};

    let [p, z] = discovery_p_value(10, 3.2_f64)?;
    assert!(p > 0.0 && p < 1.0);
    assert!(z > 0.0);
    let recovered = normal_sf(z)?;
    assert!((recovered - p).abs() <= 32.0 * f64::EPSILON * p);
    let limit = upper_limit(0, 0.9_f64)?;
    assert!(limit > 0.0);
    Ok::<(), Error>(())
}

#[test]
fn readme_lists_every_root_function_in_ordered_sections() {
    // Given root re-exports, when the README is read, then every function has an index row.
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute a discovery significance",
        "## Find a function",
        "## Handle errors and choose a float type",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        let (_, rest) = remaining.split_once(heading).unwrap_or_default();
        assert!(!rest.is_empty(), "missing or misplaced heading: {heading}");
        remaining = rest;
    }
    for line in include_str!("../src/lib.rs").lines() {
        if line.starts_with("pub use ") && !line.contains("error::") {
            if let Some((_, names)) = line.split_once('{') {
                for name in names.trim_end_matches("};").split(',').map(str::trim) {
                    assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
                }
            }
        }
    }
    // Given the README block, its test must retain the same statements as the published example.
    let (_, blocks) = readme.split_once("```rust\n").unwrap_or_default();
    let (body, _) = blocks.split_once("```").unwrap_or_default();
    assert_ne!(body, "");
    let test_source = include_str!("doc_examples.rs");
    let (_, example) = test_source
        .split_once("fn readme_block_1()")
        .unwrap_or_default();
    let (example, _) = example.split_once("\n}").unwrap_or_default();
    for line in body.lines().filter(|line| !line.is_empty()) {
        assert!(example.lines().any(|test_line| test_line.trim() == line));
    }
    assert_eq!(readme.matches("```rust\n").count(), 1);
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
fn gaussian_p_values_and_significances_block_1() -> Result<(), ricemath_phys_stats::Error> {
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
fn poisson_probabilities_and_confidence_limits_block_1() -> Result<(), ricemath_phys_stats::Error> {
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
fn asimov_discovery_and_exclusion_significance_block_1() -> Result<(), ricemath_phys_stats::Error> {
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
fn observed_count_significance_block_1() -> Result<(), ricemath_phys_stats::Error> {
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
fn guide_documented_edge_inputs() -> Result<(), ricemath_phys_stats::Error> {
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
    let (_, tasks) = readme
        .split_once("## What you can compute")
        .unwrap_or_default();
    let (tasks, _) = tasks.split_once("\n## ").unwrap_or_default();
    assert_ne!(tasks, "");
    for task in tasks.lines().filter(|line| line.starts_with("- ")) {
        let (_, target) = task.split_once("](docs/guide/").unwrap_or_default();
        let (target, _) = target.split_once(')').unwrap_or_default();
        assert!(!target.is_empty(), "task has no guide: {task}");
        assert!(
            index.contains(&format!("]({target})")),
            "index missing {target}"
        );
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
        for tail in page.split("](").skip(1) {
            let (target, _) = tail.split_once(')').unwrap_or_default();
            assert!(!target.is_empty(), "empty link in {}", path.display());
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
fn asymptotic_profile_likelihood_p_values_block_1() -> Result<(), ricemath_phys_stats::Error> {
    use ricemath_phys_stats::{Error, cls_from_q, expected_cls_limit};
    use ricemath_phys_stats::{p_value_from_q, p_value_q_tilde};

    let q = 4.0_f64; // Dimensionless supplied test statistic.
    let q_asimov = 4.0; // Same statistic on the Asimov data.
    let [p, z] = p_value_from_q(q)?;
    let [p_tilde, z_tilde] = p_value_q_tilde(q, 1.0)?; // mu / sigma = 1.
    let cls = cls_from_q(q, q_asimov)?;
    let sigma = 2.0; // Signal-estimator standard deviation in expected events.
    let minus_one = expected_cls_limit(sigma, 0.9, -1.0)?;
    let median = expected_cls_limit(sigma, 0.9, 0.0)?;
    let plus_one = expected_cls_limit(sigma, 0.9, 1.0)?;
    println!("p={p}, Z={z}; boundary p={p_tilde}, Z={z_tilde}; CLs={cls}");
    println!("Expected limits: {minus_one}, {median}, {plus_one} events");
    assert!(p_tilde < p && z_tilde > z);
    assert!(minus_one < median && median < plus_one);
    Ok::<(), Error>(())
}

#[test]
fn cls_signal_limits_and_expected_bands_block_1() -> Result<(), ricemath_phys_stats::Error> {
    use ricemath_phys_stats::{Error, cls_expected_limits, cls_upper_limit, cls_values};

    let n = 3; // Observed events.
    let b = 2.0_f64; // Expected background events.
    let cl = 0.9; // Fractional confidence level.
    let upper = cls_upper_limit(n, b, cl)?;
    let [signal_background, background, ratio] = cls_values(n, upper, b)?;
    let [minus_two, minus_one, median, plus_one, plus_two] = cls_expected_limits(b, cl)?;
    println!(
        "Signal limit={upper} events; CLs+b={signal_background}, CLb={background}, CLs={ratio}"
    );
    println!("Expected bands: {minus_two}, {minus_one}, {median}, {plus_one}, {plus_two}");
    assert!((ratio - (1.0 - cl)).abs() <= 32.0 * f64::EPSILON);
    assert!(minus_two <= minus_one && minus_one <= median);
    assert!(median <= plus_one && plus_one <= plus_two);
    Ok::<(), Error>(())
}

#[test]
fn feldman_cousins_poisson_intervals_block_1() -> Result<(), ricemath_phys_stats::Error> {
    use ricemath_phys_stats::{Error, fc_acceptance, fc_interval};

    let n = 3; // Observed events.
    let b = 1.0_f64; // Expected background events.
    let cl = 0.9; // Fractional confidence level.
    let step = 0.1; // Grid spacing in expected signal events.
    let mu_max = 15.0; // Grid end in expected signal events.
    let [lo, hi] = fc_interval(n, b, cl, step, mu_max)?;
    let [n_low, n_high] = fc_acceptance(hi, b, cl)?;
    println!("Signal interval=[{lo}, {hi}] events on a grid of step {step}");
    println!("Accepted counts at the upper endpoint=[{n_low}, {n_high}]");
    assert!(lo <= hi && hi < mu_max);
    assert!(n_low <= n && n <= n_high);
    Ok::<(), Error>(())
}

#[test]
fn li_ma_on_off_profile_likelihood_block_1() -> Result<(), ricemath_phys_stats::Error> {
    use ricemath_phys_stats::{Error, li_ma_z, onoff_profile_b, onoff_q};

    let n_on = 15; // Observed source-region events.
    let n_off = 40; // Observed background-region events.
    let alpha = 0.25_f64; // Scales the off-region mean to on-region background.
    let tau = 1.0 / alpha; // Off-region mean = tau * on-region background.
    let s = 5.0; // Proposed expected on-region signal events.
    let z = li_ma_z(n_on, n_off, alpha)?;
    let b = onoff_profile_b(n_on, n_off, tau, s)?;
    let q = onoff_q(n_on, n_off, tau, s)?;
    let q_zero = onoff_q(n_on, n_off, tau, 0.0)?;
    println!("Li-Ma Z={z} sigma; profiled background={b} events; q(s)={q}");
    assert!(z > 0.0 && b > 0.0 && q >= 0.0);
    assert!((z * z - q_zero).abs() <= 64.0 * f64::EPSILON * q_zero);
    Ok::<(), Error>(())
}

#[test]
fn look_elsewhere_global_p_values_block_1() -> Result<(), ricemath_phys_stats::Error> {
    use ricemath_phys_stats::{Error, gross_vitells_p_global, p_value_from_q};
    use ricemath_phys_stats::{sidak_p_global, trials_factor};

    let q = 25.0_f64; // Dimensionless local test statistic, not Z.
    let n_ref = 2.0; // Expected number of up-crossings at the reference level.
    let q_ref = 1.0; // Dimensionless reference test-statistic level.
    let [p_local, _] = p_value_from_q(q)?;
    let bound = gross_vitells_p_global(q, n_ref, q_ref)?;
    let factor = trials_factor(q, n_ref, q_ref)?;
    let independent = sidak_p_global(p_local, 100.0)?;
    println!("Local p={p_local}; Gross-Vitells bound={bound}, factor={factor}");
    println!("Sidak global p for independent trials={independent}");
    assert!(bound >= p_local && factor >= 1.0);
    assert!(independent >= p_local && independent <= 1.0);
    Ok::<(), Error>(())
}

#[test]
fn remaining_guides_documented_edge_inputs() -> Result<(), ricemath_phys_stats::Error> {
    // Given guide edge cases, when evaluated, then boundaries and failure modes match the text.
    use ricemath_phys_stats::{Error, cls_expected_limits, cls_from_q, cls_values};
    use ricemath_phys_stats::{fc_acceptance, fc_interval, gross_vitells_p_global, li_ma_z};
    use ricemath_phys_stats::{p_value_from_q, p_value_q_tilde, sidak_p_global, trials_factor};

    assert!(matches!(
        cls_expected_limits(0.0_f64, 0.9),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    let [_, _, cls] = cls_values(0, 0.0_f64, 0.0)?;
    assert_eq!(cls.to_bits(), 1.0_f64.to_bits());
    assert_eq!(fc_acceptance(0.0_f64, 0.0, 0.9)?, [0, 0]);
    assert!(matches!(
        fc_interval(0, 0.0_f64, 0.9, 0.1, 0.0),
        Err(Error::NoValue { .. })
    ));
    let [p, z] = p_value_from_q(0.0_f64)?;
    assert_eq!(p.to_bits(), 0.5_f64.to_bits());
    assert_eq!(z.to_bits(), 0.0_f64.to_bits());
    assert_eq!(
        p_value_from_q(1.0_f64)?.map(f64::to_bits),
        p_value_q_tilde(1.0_f64, 1.0)?.map(f64::to_bits)
    );
    assert!(matches!(
        cls_from_q(10_000.0_f32, 0.0),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(li_ma_z(0, 0, 0.5_f64)?.to_bits(), 0.0_f64.to_bits());
    assert!(li_ma_z(1, 40, 0.25_f64)? < 0.0);
    assert!(gross_vitells_p_global(0.0_f64, 2.0, 0.0)? > 1.0);
    assert_eq!(
        trials_factor(4.0_f64, 0.0, 1.0)?.to_bits(),
        1.0_f64.to_bits()
    );
    for p in [0.0_f64, 1.0] {
        assert_eq!(sidak_p_global(p, 10.0)?.to_bits(), p.to_bits());
    }
    Ok(())
}
