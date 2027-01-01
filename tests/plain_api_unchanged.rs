//! Plain-call compatibility pins, independent of the accuracy oracle.
//! Regenerate deliberately: `bash tools/oracle/gen_plain_api.sh`
//! The generator writes `tests/data/plain_api.txt`; these tests never write it.

use core::fmt::Write;
use ricemath_phys_stats::*;
use std::collections::BTreeMap;
use std::path::Path;

type Pins = BTreeMap<String, String>;

// The C names error_kind, error_kind_name and version are pinned as `c::` lines by their header text.

fn signatures() -> Result<Pins, Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pins = Pins::new();
    for entry in std::fs::read_dir(root.join("src"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path)?;
        let source = source.split("#[cfg(test)]").next().ok_or("source")?;
        let module = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("module name")?;
        for tail in source.split("pub fn ").skip(1) {
            let signature = tail.split_once('{').ok_or("function body")?.0;
            let name = signature.split(['<', '(']).next().ok_or("function name")?;
            pins.insert(
                format!("rust::{module}::{name}"),
                signature.split_whitespace().collect::<Vec<_>>().join(" "),
            );
        }
        if module == "float" {
            let body = source
                .split("pub trait Float")
                .nth(1)
                .and_then(|s| s.split("\n}").next())
                .ok_or("Float trait")?;
            for line in body.lines().map(str::trim).filter(|s| s.starts_with("fn ")) {
                let name = line
                    .strip_prefix("fn ")
                    .ok_or("trait method")?
                    .split('(')
                    .next()
                    .ok_or("method name")?;
                pins.insert(format!("rust::Float::{name}"), line.to_owned());
            }
        }
    }
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_physstats.h"))?;
    for line in header.lines().filter(|s| s.ends_with(");")) {
        let name = line
            .split('(')
            .next()
            .and_then(|s| s.split_whitespace().last())
            .ok_or("C function name")?
            .trim_start_matches('*');
        // Generated input forms have their own example and edge tests.
        if ["_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|base| header.contains(&format!("{base}(")))
        }) {
            continue;
        }
        pins.insert(
            format!("c::{name}"),
            line.split_whitespace().collect::<Vec<_>>().join(" "),
        );
    }
    Ok(pins)
}

/// The result bits of one value list, as hex text.
fn hex<T: Float>(values: &[T]) -> String {
    values
        .iter()
        .map(|v| {
            if T::MANTISSA_DIGITS == 24 {
                format!("{:08x}", f32::from_f64(v.to_f64()).to_bits())
            } else {
                format!("{:016x}", v.to_f64().to_bits())
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The pins of the functions of the fit statistics, the fractions, the Gauss intervals and the ratios.
fn more_results<T: Float>(pins: &mut Pins, typ: &str) -> Result<(), Box<dyn core::error::Error>> {
    for point in 1..=3_u16 {
        let x = T::from(point);
        let n = u32::from(point) + 2;
        let b = x + T::ONE;
        let cl = T::from_f64(0.8) + x * T::from_f64(0.04);
        macro_rules! pin {
            ($name:ident, $values:expr) => {{
                let values: Vec<T> = $values;
                pins.insert(
                    format!("bits::{typ}::{}::{point}", stringify!($name)),
                    hex(&values),
                );
            }};
        }
        macro_rules! scalar {
            ($name:ident, $($arg:expr),+) => { pin!($name, vec![$name($($arg),+)?]); };
        }
        scalar!(beta_cdf, x / T::from(4), x + T::HALF, b);
        scalar!(beta_quantile, x / T::from(4), x + T::HALF, b);
        let counts = [n, n + 1];
        let model = [x, b];
        scalar!(cash, &counts, &model);
        scalar!(cstat, &counts, &model);
        pin!(cstat_expected, cstat_expected(&model)?.to_vec());
        scalar!(wstat, &counts, &[n + 2, n], T::HALF, &model);
        pin!(fc_gauss_acceptance, fc_gauss_acceptance(x, cl)?.to_vec());
        pin!(fc_gauss_interval, fc_gauss_interval(x, cl)?.to_vec());
        pin!(
            fc_gauss_interval_sigma,
            fc_gauss_interval_sigma(x, b, cl)?.to_vec()
        );
        pin!(
            fraction_interval_bayes,
            fraction_interval_bayes(n, n + 4, cl, T::HALF, b)?.to_vec()
        );
        pin!(
            fraction_interval_exact,
            fraction_interval_exact(n, n + 4, cl)?.to_vec()
        );
        pin!(
            fraction_interval_wilson,
            fraction_interval_wilson(n, n + 4, cl)?.to_vec()
        );
        scalar!(fraction_median_bayes, n, n + 4, T::HALF, b);
        scalar!(onoff_p_bi, n, n + 3, b);
        scalar!(onoff_z_bi, n, n + 3, b);
        let (low, high) = count_ratio_interval(n, n + 4, x, b, cl, RatioMethod::Exact)?;
        pin!(count_ratio_interval, vec![low, high.unwrap_or(T::ZERO)]);
        pin!(
            hardness_ratio_interval,
            hardness_ratio_interval(n, n + 4, x, b, cl, RatioMethod::Wilson)?.to_vec()
        );
    }
    Ok(())
}

fn results<T: Float>(pins: &mut Pins, typ: &str) -> Result<(), Box<dyn core::error::Error>> {
    more_results::<T>(pins, typ)?;
    for point in 1..=3_u16 {
        let x = T::from(point);
        let n = u32::from(point) + 2;
        let b = x + T::ONE;
        let cl = T::from_f64(0.8) + x * T::from_f64(0.04);
        macro_rules! pin {
            ($name:ident, $values:expr) => {{
                let values: Vec<T> = $values;
                let bits = values
                    .iter()
                    .map(|v| {
                        if T::MANTISSA_DIGITS == 24 {
                            format!("{:08x}", f32::from_f64(v.to_f64()).to_bits())
                        } else {
                            format!("{:016x}", v.to_f64().to_bits())
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                pins.insert(format!("bits::{typ}::{}::{point}", stringify!($name)), bits);
            }};
        }
        macro_rules! scalar {
            ($name:ident, $($arg:expr),+) => { pin!($name, vec![$name($($arg),+)?]); };
        }
        scalar!(normal_sf, x);
        scalar!(normal_cdf, x);
        scalar!(z_from_p, x / T::from(10));
        scalar!(poisson_pmf, n, b);
        scalar!(poisson_cdf, n, b);
        scalar!(poisson_sf, n, b);
        scalar!(upper_limit, n, cl);
        scalar!(lower_limit, n, cl);
        pin!(central_interval, central_interval(n, cl)?.to_vec());
        scalar!(asimov_discovery_z, x, b);
        scalar!(asimov_discovery_z_unc, x, b, T::HALF);
        scalar!(asimov_exclusion_z, x, b);
        pin!(discovery_p_value, discovery_p_value(n, b)?.to_vec());
        scalar!(lr_discovery_z, n, b);
        pin!(discovery_count, vec![T::from_u32(discovery_count(b, x)?)]);
        pin!(cls_values, cls_values(n, x, b)?.to_vec());
        scalar!(cls_upper_limit, n, b, cl);
        pin!(cls_expected_limits, cls_expected_limits(b, cl)?.to_vec());
        pin!(
            fc_acceptance,
            fc_acceptance(x, b, cl)?
                .into_iter()
                .map(T::from_u32)
                .collect()
        );
        pin!(
            fc_interval,
            fc_interval(n, b, cl, T::HALF, T::from(20))?.to_vec()
        );
        pin!(p_value_from_q, p_value_from_q(x)?.to_vec());
        pin!(p_value_q_tilde, p_value_q_tilde(x, b)?.to_vec());
        scalar!(cls_from_q, x, b);
        scalar!(expected_cls_limit, b, cl, x);
        scalar!(li_ma_z, n, n + 3, T::HALF);
        scalar!(onoff_profile_b, n, n + 3, b, x);
        scalar!(onoff_q, n, n + 3, b, x);
        scalar!(gross_vitells_p_global, b + T::from(4), T::HALF, x);
        scalar!(trials_factor, b + T::from(4), T::HALF, x);
        scalar!(sidak_p_global, x / T::from(10), b);
    }
    Ok(())
}

pub(crate) fn snapshot() -> Result<String, Box<dyn core::error::Error>> {
    let mut pins = signatures()?;
    results::<f64>(&mut pins, "f64")?;
    results::<f32>(&mut pins, "f32")?;
    let mut text = String::from(
        "# Generated by bash tools/oracle/gen_plain_api.sh; do not edit.\n# Three points: x=1,2,3; n=x+2; b=x+1; cl=0.8+0.04*x (type-rounded).\n# Other inputs and evaluation order are in tests/plain_api_unchanged.rs.\n# Hex is native f32/f64 result bits, including each small-record component.\n",
    );
    for (name, value) in pins {
        writeln!(text, "{name}\t{value}")?;
    }
    Ok(text)
}

#[cfg(test)]
fn parse(text: &str) -> Result<Pins, Box<dyn core::error::Error>> {
    let mut pins = Pins::new();
    for line in text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let (key, value) = line.split_once('\t').ok_or("pin needs a tab")?;
        assert!(
            pins.insert(key.to_owned(), value.to_owned()).is_none(),
            "duplicate {key}"
        );
    }
    Ok(pins)
}

#[cfg(test)]
fn compare(pinned: &Pins, actual: &Pins) -> Result<(), String> {
    for (key, value) in pinned {
        match actual.get(key) {
            Some(got) if got == value => (),
            Some(got) => return Err(format!("{key}: changed from {value} to {got}")),
            None => return Err(format!("{key}: missing")),
        }
    }
    Ok(())
}

#[test]
fn plain_signatures_and_result_bits_are_unchanged() -> Result<(), Box<dyn core::error::Error>> {
    let expected = parse(&std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt"),
    )?)?;
    assert!(!expected.is_empty());
    compare(&expected, &parse(&snapshot()?)?)?;
    Ok(())
}

#[test]
fn changed_or_missing_pin_names_the_function_and_additions_are_allowed() {
    let pinned = Pins::from([
        ("rust::normal::normal_sf".into(), "original".into()),
        ("c::normal_sf".into(), "original".into()),
        ("bits::f64::normal_sf::1".into(), "1234".into()),
        ("bits::f32::normal_sf::1".into(), "1234".into()),
    ]);
    for key in pinned.keys() {
        let mut actual = pinned.clone();
        actual.insert(key.clone(), "changed".into());
        assert!(compare(&pinned, &actual).is_err_and(|e| e.contains(key)));
        actual.remove(key);
        assert!(compare(&pinned, &actual).is_err_and(|e| e.contains(key)));
    }
    let mut actual = pinned.clone();
    actual.insert("rust::normal::new_function".into(), "new".into());
    assert!(compare(&pinned, &actual).is_ok());
}

#[test]
fn uncertainty_table_covers_public_functions() -> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/uncertainty-scope.md"),
    )?;
    for key in signatures()?.keys().filter(|k| k.starts_with("rust::")) {
        let name = key.rsplit("::").next().ok_or("function name")?;
        let prefix = format!("| `{name}` |");
        let row = doc
            .lines()
            .find(|line| line.starts_with(&prefix))
            .ok_or_else(|| format!("scope table missing {key}"))?;
        assert!(
            row.contains("| in scope |") || row.contains("| out of scope: "),
            "{key}: scope or exclusion reason missing"
        );
    }
    Ok(())
}

#[test]
fn pinned_scalar_functions_have_three_points_in_both_types()
-> Result<(), Box<dyn core::error::Error>> {
    let pins = parse(&std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain_api.txt"),
    )?)?;
    for (key, signature) in pins.iter().filter(|(key, signature)| {
        key.starts_with("rust::") && signature.contains("<T: Float>") && !key.ends_with("_batch")
    }) {
        let name = key.rsplit("::").next().ok_or("function name")?;
        for (typ, width) in [("f32", 8), ("f64", 16)] {
            for point in 1..=3 {
                let key = format!("bits::{typ}::{name}::{point}");
                let bits = pins
                    .get(&key)
                    .ok_or_else(|| format!("missing {key}: {signature}"))?;
                for component in bits.split(',') {
                    assert_eq!(component.len(), width, "{key}: result bit width");
                    assert!(
                        u64::from_str_radix(component, 16).is_ok(),
                        "{key}: hex result bits"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn documented_discrete_seams_are_observable() -> Result<(), Error> {
    // Given the median quantile threshold, crossing it changes the chosen count and limit.
    let threshold = libm::log(2.0);
    let [_, _, below, _, _] = cls_expected_limits(threshold - 1e-6, 0.9)?;
    let [_, _, above, _, _] = cls_expected_limits(threshold + 1e-6, 0.9)?;
    assert!(above - below > 0.1);
    // Given the FC coverage threshold at grid mu=1, crossing it admits n=0 there.
    let coverage = 1.5 * libm::exp(-1.0);
    let [_, below] = fc_interval(0, 0.0, coverage - 1e-6, 1.0, 20.0)?;
    let [_, above] = fc_interval(0, 0.0, coverage + 1e-6, 1.0, 20.0)?;
    assert_eq!((above - below).to_bits(), 1.0_f64.to_bits());
    Ok(())
}

/// All ricemath libraries use one `libm` version, so two of them work together.
#[test]
fn libm_version_is_exact() {
    let manifest =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .unwrap_or_default();
    let line = manifest
        .lines()
        .find(|l| l.starts_with("libm"))
        .unwrap_or("");
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be \"=0.2.16\": {line}"
    );
    assert!(!line.contains("force-soft-floats"), "{line}");
}
