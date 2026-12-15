//! Replay every public function for f64 and f32 and write a deterministic JSON report.

#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_phys_stats::{
    Float, asimov_discovery_z, asimov_discovery_z_unc, asimov_exclusion_z, central_interval,
    cls_expected_limits, cls_from_q, cls_upper_limit, cls_values, discovery_count,
    discovery_p_value, expected_cls_limit, fc_acceptance, fc_interval, gross_vitells_p_global,
    li_ma_z, lower_limit, lr_discovery_z, normal_cdf, normal_sf, onoff_profile_b,
    onoff_profile_b_batch, onoff_q, p_value_from_q, p_value_q_tilde, poisson_cdf, poisson_pmf,
    poisson_sf, sidak_p_global, trials_factor, upper_limit, z_from_p,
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
                .map_err(|_| ricemath_phys_stats::Error::NoValue {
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

fn render_report() -> Result<String, String> {
    // Complete all replays before opening the output, so a failed row writes no report.
    let f64_reports = first_reports::<f64>()?
        .into_iter()
        .chain(second_reports::<f64>()?);
    let f32_reports = first_reports::<f32>()?
        .into_iter()
        .chain(second_reports::<f32>()?);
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
    fn report_has_sixty_two_entries_in_type_pairs() -> Result<(), String> {
        // Given all fixture replays, rendering emits one f64/f32 pair per public function.
        let json = super::render_report()?;
        let mut entries = json.lines().filter(|line| line.contains("\"name\":"));
        for _ in 0..31 {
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
