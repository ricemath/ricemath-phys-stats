//! Replay every public function for f64 and f32 and write a deterministic JSON report.

#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_phys_stats::{
    Error, Float, asimov_discovery_z, asimov_discovery_z_unc, asimov_exclusion_z, beta_cdf,
    beta_quantile, cash, central_interval, cls_expected_limits, cls_from_q, cls_upper_limit,
    cls_values, cstat, cstat_expected, discovery_count, discovery_p_value, expected_cls_limit,
    fc_acceptance, fc_gauss_acceptance, fc_gauss_interval, fc_interval, fraction_interval_bayes,
    fraction_interval_exact, fraction_interval_wilson, fraction_median_bayes,
    gross_vitells_p_global, li_ma_z, lower_limit, lr_discovery_z, normal_cdf, normal_sf,
    onoff_p_bi, onoff_profile_b, onoff_profile_b_batch, onoff_q, onoff_z_bi, p_value_from_q,
    p_value_q_tilde, poisson_cdf, poisson_pmf, poisson_sf, sidak_p_global, trials_factor,
    upper_limit, wstat, z_from_p,
};

use core::fmt::Write;

macro_rules! replay {
    ($typ:ty, $name:ident, $case:expr) => {
        (
            stringify!($name),
            common::replay::<$typ, _>(stringify!($name), $case)?,
        )
    };
}

fn first_reports<T: Float>() -> Result<[(&'static str, common::Report); 15], String> {
    // Module declaration order, then the order of the functions in each module.
    Ok([
        replay!(T, asimov_discovery_z, |c| Ok(vec![asimov_discovery_z(
            c.arg(0),
            c.arg(1)
        )?])),
        replay!(T, asimov_discovery_z_unc, |c| Ok(vec![
            asimov_discovery_z_unc(c.arg(0), c.arg(1), c.arg(2))?
        ])),
        replay!(T, asimov_exclusion_z, |c| Ok(vec![asimov_exclusion_z(
            c.arg(0),
            c.arg(1)
        )?])),
        replay!(
            T,
            p_value_from_q,
            |c| Ok(p_value_from_q(c.arg(0))?.to_vec())
        ),
        replay!(T, p_value_q_tilde, |c| Ok(p_value_q_tilde(
            c.arg(0),
            c.arg(1)
        )?
        .to_vec())),
        replay!(T, cls_from_q, |c| Ok(vec![cls_from_q(c.arg(0), c.arg(1))?])),
        replay!(T, expected_cls_limit, |c| Ok(vec![expected_cls_limit(
            c.arg(0),
            c.arg(1),
            c.arg(2)
        )?])),
        replay!(T, cls_values, |c| Ok(cls_values(
            c.count(0),
            c.arg(1),
            c.arg(2)
        )?
        .to_vec())),
        replay!(T, cls_upper_limit, |c| Ok(vec![cls_upper_limit(
            c.count(0),
            c.arg(1),
            c.arg(2)
        )?])),
        replay!(T, cls_expected_limits, |c| Ok(cls_expected_limits(
            c.arg(0),
            c.arg(1)
        )?
        .to_vec())),
        replay!(T, discovery_p_value, |c| Ok(discovery_p_value(
            c.count(0),
            c.arg(1)
        )?
        .to_vec())),
        replay!(T, lr_discovery_z, |c| Ok(vec![lr_discovery_z(
            c.count(0),
            c.arg(1)
        )?])),
        replay!(T, discovery_count, |c| Ok(common::counts(&[
            discovery_count(c.arg::<T>(0), c.arg::<T>(1))?
        ]))),
        replay!(T, fc_acceptance, |c| Ok(common::counts(
            &fc_acceptance::<T>(c.arg(0), c.arg(1), c.arg(2))?
        ))),
        replay!(T, fc_interval, |c| Ok(fc_interval(
            c.count(0),
            c.arg(1),
            c.arg(2),
            c.arg(3),
            c.arg(4)
        )?
        .to_vec())),
    ])
}

fn second_reports<T: Float>() -> Result<[(&'static str, common::Report); 16], String> {
    Ok([
        replay!(T, gross_vitells_p_global, |c| Ok(vec![
            gross_vitells_p_global(c.arg(0), c.arg(1), c.arg(2))?
        ])),
        replay!(T, trials_factor, |c| Ok(vec![trials_factor(
            c.arg(0),
            c.arg(1),
            c.arg(2)
        )?])),
        replay!(T, sidak_p_global, |c| Ok(vec![sidak_p_global(
            c.arg(0),
            c.arg(1)
        )?])),
        replay!(T, upper_limit, |c| Ok(vec![upper_limit(
            c.count(0),
            c.arg(1)
        )?])),
        replay!(T, lower_limit, |c| Ok(vec![lower_limit(
            c.count(0),
            c.arg(1)
        )?])),
        replay!(T, central_interval, |c| Ok(central_interval(
            c.count(0),
            c.arg(1)
        )?
        .to_vec())),
        replay!(T, normal_sf, |c| Ok(vec![normal_sf(c.arg(0))?])),
        replay!(T, normal_cdf, |c| Ok(vec![normal_cdf(c.arg(0))?])),
        replay!(T, z_from_p, |c| Ok(vec![z_from_p(c.arg(0))?])),
        replay!(T, li_ma_z, |c| Ok(vec![li_ma_z(
            c.count(0),
            c.count(1),
            c.arg(2)
        )?])),
        replay!(T, onoff_profile_b, |c| Ok(vec![onoff_profile_b(
            c.count(0),
            c.count(1),
            c.arg(2),
            c.arg(3)
        )?])),
        (
            "onoff_profile_b_batch",
            common::replay::<T, _>("onoff_profile_b", |c| {
                let mut out = [Ok(T::ZERO)];
                onoff_profile_b_batch(
                    &[c.count(0)],
                    &[c.count(1)],
                    &[c.arg(2)],
                    &[c.arg(3)],
                    &mut out,
                )
                .map_err(|_| Error::NoValue {
                    reason: "batch length",
                })?;
                let [value] = out;
                Ok(vec![value?])
            })?,
        ),
        replay!(T, onoff_q, |c| Ok(vec![onoff_q(
            c.count(0),
            c.count(1),
            c.arg(2),
            c.arg(3)
        )?])),
        replay!(T, poisson_pmf, |c| Ok(vec![poisson_pmf(
            c.count(0),
            c.arg(1)
        )?])),
        replay!(T, poisson_cdf, |c| Ok(vec![poisson_cdf(
            c.count(0),
            c.arg(1)
        )?])),
        replay!(T, poisson_sf, |c| Ok(vec![poisson_sf(
            c.count(0),
            c.arg(1)
        )?])),
    ])
}

/// Tolerance of a row of a `tests/data/*.tsv` file: `|got - want| <= abs + rel * |want|`, the
/// numbers of the test of the function. For `f32` the bound is at least 64 times the `EPSILON`.
#[derive(Clone, Copy)]
struct Tol {
    rel: f64,
    abs: f64,
}

/// Replays the rows of `kind` in a data file. `args` splits the argument field; `f` gives the
/// values of the function; the wanted values start at column `skip` of the value field.
/// A wanted `nan` means the function must give an error. The `worst` error is in units of
/// `EPSILON * |want|` (`EPSILON` when want is 0).
fn replay_tsv<T: Float>(
    file: &str,
    kind: &str,
    skip: usize,
    tol: Tol,
    f: impl Fn(&Args<'_>) -> Result<Vec<T>, Error>,
) -> Result<common::Report, String> {
    let path = format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let eps = T::EPSILON.to_f64();
    let floor = if T::MANTISSA_DIGITS < 53 {
        64.0 * eps
    } else {
        0.0
    };
    let (rel, abs) = (tol.rel.max(floor), tol.abs.max(floor));
    let mut report = common::Report::default();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let mut parts = line.split('\t');
        if parts.next() != Some(kind) {
            continue;
        }
        let args: Vec<&str> = parts.next().ok_or("no arguments")?.split('|').collect();
        let vals: Vec<f64> = parts
            .next()
            .ok_or("no values")?
            .split(' ')
            .map(|v| v.parse().map_err(|_| format!("{v}: not a number")))
            .collect::<Result<_, _>>()?;
        let wants = vals.get(skip..).ok_or("no wanted value")?;
        if T::MANTISSA_DIGITS < 53 && !f32_can_take(&args, &vals) {
            continue;
        }
        report.rows += 1;
        let got = f(&Args(&args));
        if wants.first().is_some_and(|w| w.is_nan()) {
            if got.is_ok() {
                return Err(format!("{kind} {args:?}: an error was wanted"));
            }
            report.error_rows += 1;
            continue;
        }
        let got = got.map_err(|e| format!("{kind} {args:?}: {e}"))?;
        for (g, w) in got.iter().zip(wants) {
            let diff = (g.to_f64() - w).abs();
            if diff > abs + rel * w.abs() {
                return Err(format!("{kind} {args:?}: got {} want {w}", g.to_f64()));
            }
            let scale = if *w == 0.0 { 1.0 } else { w.abs() };
            report.worst = report.worst.max(diff / (eps * scale));
        }
    }
    if report.rows == 0 {
        return Err(format!("{file}: no row of kind {kind}"));
    }
    Ok(report)
}

/// An `f32` replay skips a row that `f32` cannot hold: a number of 100000 or more in the
/// arguments (the rounding of the input moves the result by more than the tolerance), or a wanted
/// value that is not zero and below the smallest normal `f32`.
fn f32_can_take(args: &[&str], wants: &[f64]) -> bool {
    let big = args
        .iter()
        .flat_map(|a| a.split(' '))
        .filter_map(|v| v.parse::<f64>().ok())
        .any(|v| v.abs() >= 1e5);
    let tiny = wants
        .iter()
        .any(|w| *w != 0.0 && w.abs() < f64::from(f32::MIN_POSITIVE));
    !big && !tiny
}

/// The argument fields of a row.
struct Args<'a>(&'a [&'a str]);

impl<'a> Args<'a> {
    fn at(&self, i: usize) -> Result<&'a str, Error> {
        self.0.get(i).copied().ok_or(Error::NoValue {
            reason: "fixture field",
        })
    }
}

fn num<T: Float>(s: &str) -> Result<T, Error> {
    s.parse::<f64>()
        .map(T::from_f64)
        .map_err(|_| Error::NoValue {
            reason: "fixture text",
        })
}

fn int(s: &str) -> Result<u32, Error> {
    s.parse().map_err(|_| Error::NoValue {
        reason: "fixture text",
    })
}

fn ints(s: &str) -> Result<Vec<u32>, Error> {
    s.split(' ').map(int).collect()
}

fn nums<T: Float>(s: &str) -> Result<Vec<T>, Error> {
    s.split(' ').map(num::<T>).collect()
}

const FRACTION: &str = "fraction_cash.tsv";
const ZBI: &str = "z_bi_fc_gauss.tsv";

fn count_reports<T: Float>() -> Result<[(&'static str, common::Report); 6], String> {
    let t = |rel, abs| Tol { rel, abs };
    Ok([
        (
            "beta_cdf",
            replay_tsv::<T>(FRACTION, "beta_cdf", 0, t(1e-9, 1e-14), |a| {
                Ok(vec![beta_cdf(
                    num::<T>(a.at(0)?)?,
                    num::<T>(a.at(1)?)?,
                    num::<T>(a.at(2)?)?,
                )?])
            })?,
        ),
        (
            "beta_quantile",
            replay_tsv::<T>(FRACTION, "beta_quantile", 0, t(1e-12, 1e-14), |a| {
                Ok(vec![beta_quantile(
                    num::<T>(a.at(0)?)?,
                    num::<T>(a.at(1)?)?,
                    num::<T>(a.at(2)?)?,
                )?])
            })?,
        ),
        (
            "cash",
            replay_tsv::<T>(FRACTION, "cash", 0, t(1e-13, 1e-13), |a| {
                Ok(vec![cash(&ints(a.at(0)?)?, &nums::<T>(a.at(1)?)?)?])
            })?,
        ),
        (
            "cstat",
            replay_tsv::<T>(FRACTION, "cstat", 0, t(1e-13, 1e-13), |a| {
                Ok(vec![cstat(&ints(a.at(0)?)?, &nums::<T>(a.at(1)?)?)?])
            })?,
        ),
        (
            "cstat_expected",
            replay_tsv::<T>(FRACTION, "cstat_expected", 0, t(1e-9, 1e-12), |a| {
                Ok(cstat_expected(&[num::<T>(a.at(0)?)?])?.to_vec())
            })?,
        ),
        (
            "wstat",
            replay_tsv::<T>(FRACTION, "wstat", 0, t(1e-12, 1e-12), |a| {
                Ok(vec![wstat(
                    &ints(a.at(0)?)?,
                    &ints(a.at(1)?)?,
                    num::<T>(a.at(2)?)?,
                    &nums::<T>(a.at(3)?)?,
                )?])
            })?,
        ),
    ])
}

fn fraction_reports<T: Float>() -> Result<[(&'static str, common::Report); 4], String> {
    let t = |rel, abs| Tol { rel, abs };
    Ok([
        (
            "fraction_interval_bayes",
            replay_tsv::<T>(FRACTION, "bayes", 0, t(1e-11, 1e-14), |a| {
                Ok(fraction_interval_bayes(
                    int(a.at(0)?)?,
                    int(a.at(1)?)?,
                    num::<T>(a.at(2)?)?,
                    num::<T>(a.at(3)?)?,
                    num::<T>(a.at(4)?)?,
                )?
                .to_vec())
            })?,
        ),
        (
            "fraction_interval_exact",
            replay_tsv::<T>(FRACTION, "exact", 0, t(1e-10, 1e-14), |a| {
                Ok(
                    fraction_interval_exact(int(a.at(0)?)?, int(a.at(1)?)?, num::<T>(a.at(2)?)?)?
                        .to_vec(),
                )
            })?,
        ),
        (
            "fraction_interval_wilson",
            replay_tsv::<T>(FRACTION, "wilson", 0, t(1e-10, 1e-14), |a| {
                Ok(
                    fraction_interval_wilson(int(a.at(0)?)?, int(a.at(1)?)?, num::<T>(a.at(2)?)?)?
                        .to_vec(),
                )
            })?,
        ),
        (
            "fraction_median_bayes",
            replay_tsv::<T>(FRACTION, "median", 0, t(1e-11, 1e-14), |a| {
                Ok(vec![fraction_median_bayes(
                    int(a.at(0)?)?,
                    int(a.at(1)?)?,
                    num::<T>(a.at(2)?)?,
                    num::<T>(a.at(3)?)?,
                )?])
            })?,
        ),
    ])
}

fn gauss_reports<T: Float>() -> Result<[(&'static str, common::Report); 4], String> {
    let t = |rel, abs| Tol { rel, abs };
    Ok([
        (
            "fc_gauss_acceptance",
            replay_tsv::<T>(ZBI, "fcacc", 0, t(1e-10, 1e-10), |a| {
                Ok(fc_gauss_acceptance(num::<T>(a.at(0)?)?, num::<T>(a.at(1)?)?)?.to_vec())
            })?,
        ),
        (
            "fc_gauss_interval",
            replay_tsv::<T>(ZBI, "fcint", 0, t(1e-9, 1e-9), |a| {
                Ok(fc_gauss_interval(num::<T>(a.at(0)?)?, num::<T>(a.at(1)?)?)?.to_vec())
            })?,
        ),
        (
            "onoff_p_bi",
            replay_tsv::<T>(ZBI, "zbi", 0, t(1e-11, 0.0), |a| {
                Ok(vec![onoff_p_bi(
                    int(a.at(0)?)?,
                    int(a.at(1)?)?,
                    num::<T>(a.at(2)?)?,
                )?])
            })?,
        ),
        (
            "onoff_z_bi",
            replay_tsv::<T>(ZBI, "zbi", 1, t(1e-11, 1e-11), |a| {
                Ok(vec![onoff_z_bi(
                    int(a.at(0)?)?,
                    int(a.at(1)?)?,
                    num::<T>(a.at(2)?)?,
                )?])
            })?,
        ),
    ])
}

fn render_report() -> Result<String, String> {
    // Complete all replays before opening the output, so a failed row writes no report.
    let f64_reports = first_reports::<f64>()?
        .into_iter()
        .chain(second_reports::<f64>()?)
        .chain(count_reports::<f64>()?)
        .chain(fraction_reports::<f64>()?)
        .chain(gauss_reports::<f64>()?);
    let f32_reports = first_reports::<f32>()?
        .into_iter()
        .chain(second_reports::<f32>()?)
        .chain(count_reports::<f32>()?)
        .chain(fraction_reports::<f32>()?)
        .chain(gauss_reports::<f32>()?);
    let mut json = String::from("[\n");
    let mut separator = "";
    for ((name, double), (_, single)) in f64_reports.zip(f32_reports) {
        for (typ, report) in [("f64", double), ("f32", single)] {
            write!(json,
                "{separator}  {{\"name\":\"{name}\",\"type\":\"{typ}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}",
                report.rows, report.error_rows, report.x_rows, report.worst
            ).map_err(|e| e.to_string())?;
            separator = ",\n";
        }
    }
    json.push_str("\n]\n");
    Ok(json)
}

fn main() -> Result<(), String> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| "usage: validation_report <output-path>".to_string())?;
    let json = render_report()?;
    std::fs::write(&path, json)
        .map_err(|e| format!("{}: {e}", std::path::Path::new(&path).display()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn report_has_ninety_entries_in_type_pairs() -> Result<(), String> {
        // Given all fixture replays, rendering emits one f64/f32 pair per public function.
        let json = super::render_report()?;
        let mut entries = json.lines().filter(|line| line.contains("\"name\":"));
        for _ in 0..45 {
            assert!(
                entries
                    .next()
                    .is_some_and(|line| line.contains("\"type\":\"f64\""))
            );
            assert!(
                entries
                    .next()
                    .is_some_and(|line| line.contains("\"type\":\"f32\""))
            );
        }
        assert!(entries.next().is_none());
        Ok(())
    }
}
