//! Replays the fixture rows through the exported C functions and compares each call with the Rust core.
#![cfg(test)]

use core::ffi::c_char;
use std::io::Write;

use ricemath_phys_stats::Error;
use ricemath_phys_stats_capi as capi;

const F64_ROWS: &str = include_str!("../../tests/fixtures/cases.tsv");
const F32_ROWS: &str = include_str!("../../tests/fixtures/cases_f32.tsv");

/// An output buffer of a C function: its start value and its bits.
trait Out: Copy {
    fn sentinel() -> Self;
    fn bits(&self) -> Vec<u64>;
}
impl Out for f64 {
    fn sentinel() -> Self {
        -17.0
    }
    fn bits(&self) -> Vec<u64> {
        vec![self.to_bits()]
    }
}
impl Out for f32 {
    fn sentinel() -> Self {
        -17.0
    }
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(self.to_bits())]
    }
}
impl Out for u32 {
    fn sentinel() -> Self {
        4_000_000_007
    }
    fn bits(&self) -> Vec<u64> {
        vec![u64::from(*self)]
    }
}
impl<T: Out, const N: usize> Out for [T; N] {
    fn sentinel() -> Self {
        [T::sentinel(); N]
    }
    fn bits(&self) -> Vec<u64> {
        self.iter().flat_map(Out::bits).collect()
    }
}

/// What a C call showed: the code, the bits of its output buffer and the detail field.
#[derive(Clone, Debug, PartialEq)]
struct Obs {
    code: i32,
    bits: Vec<u64>,
    field: String,
}

fn field_text(field: &[c_char; 32]) -> String {
    let bytes: Vec<u8> = field
        .iter()
        .map(|c| u8::from_ne_bytes(c.to_ne_bytes()))
        .take_while(|b| *b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Construct expected details independently of the binding's error conversion.
fn expected_detail(code: i32, field: &str, reason: &str) -> capi::RmPhysstatsErrorDetail {
    let mut detail = capi::RmPhysstatsErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    for (slot, byte) in detail.field.iter_mut().zip(field.bytes()) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    for (slot, byte) in detail.reason.iter_mut().zip(reason.bytes()) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    detail
}

/// Calls C through `call` with its own buffers and compares with the core result.
/// `table` maps a core error name to the position of the C parameter (counted from 1).
fn check<O: Out>(
    what: &str,
    core: Result<O, Error>,
    table: &[(&str, i32)],
    call: impl FnOnce(*mut O, *mut capi::RmPhysstatsErrorDetail) -> i32,
) -> Result<Obs, String> {
    let mut out = O::sentinel();
    let mut detail = capi::RmPhysstatsErrorDetail {
        code: -1,
        set: u32::MAX,
        expected: u64::MAX,
        found: u64::MAX,
        index: u64::MAX,
        expected_value: -1.0,
        found_value: -1.0,
        field: [1; 32],
        reason: [1; 128],
    };
    let rc = call(&raw mut out, &raw mut detail);
    let got = Obs {
        code: rc,
        bits: out.bits(),
        field: field_text(&detail.field),
    };
    let want = match core {
        Ok(value) => (0, value.bits(), String::new(), ""),
        Err(Error::InvalidInput { name, reason }) => {
            let position = table
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, p)| *p)
                .ok_or_else(|| format!("{what}: core error name {name} is not in the table"))?;
            (
                1 + 256 * position,
                O::sentinel().bits(),
                name.to_string(),
                reason,
            )
        }
        Err(Error::NoValue { reason }) => (2, O::sentinel().bits(), String::new(), reason),
        Err(e) => return Err(format!("{what}: unexpected core error {e:?}")),
    };
    let expected = expected_detail(want.0, &want.2, want.3);
    if detail != expected {
        return Err(format!("{what}: C detail {detail:?}; wanted {expected:?}"));
    }
    if (got.code, &got.bits, &got.field) == (want.0, &want.1, &want.2) {
        Ok(got)
    } else {
        Err(format!(
            "{what}: C gave code {} bits {:x?} field {:?}; wanted code {} bits {:x?} field {:?}",
            got.code, got.bits, got.field, want.0, want.1, want.2
        ))
    }
}

macro_rules! argty {
    (real, $t:ty) => {
        $t
    };
    (count, $t:ty) => {
        u32
    };
}

/// One function for one type: parse the row arguments, call core and C once each.
macro_rules! body {
    ($t:ty, $name:ident, $cfn:ident, ($($arg:ident: $kind:ident),*), [$($err:tt),*], $args:ident) => {{
        let mut it = $args.iter();
        $(
            let $arg: argty!($kind, $t) = it
                .next()
                .and_then(|s| s.trim().parse().ok())
                .ok_or_else(|| format!("{}: bad argument {}", stringify!($cfn), stringify!($arg)))?;
        )*
        check(
            stringify!($cfn),
            ricemath_phys_stats::$name($($arg),*),
            &[$($err),*],
            |out, detail| {
                // SAFETY: `out` and `detail` point to live, separate buffers of the right type.
                unsafe { capi::$cfn($($arg,)* out, detail) }
            },
        )
    }};
}

/// The one table: core function, C names (f64, f32), C parameters, and core error name to C position.
macro_rules! table {
    ($(($name:ident, $c64:ident, $c32:ident, $params:tt, $errs:tt)),* $(,)?) => {
        $(
            mod $name {
                use super::{capi, check, Obs};
                pub(super) fn f64(args: &[&str]) -> Result<Obs, String> {
                    body!(f64, $name, $c64, $params, $errs, args)
                }
                pub(super) fn f32(args: &[&str]) -> Result<Obs, String> {
                    body!(f32, $name, $c32, $params, $errs, args)
                }
            }
        )*
        fn call_f64(name: &str, args: &[&str]) -> Option<Result<Obs, String>> {
            match name {
                $(stringify!($name) => Some($name::f64(args)),)*
                _ => None,
            }
        }
        fn call_f32(name: &str, args: &[&str]) -> Option<Result<Obs, String>> {
            match name {
                $(stringify!($name) => Some($name::f32(args)),)*
                _ => None,
            }
        }
    };
}

table! {
    (asimov_discovery_z, rm_physstats_asimov_discovery_z, rm_physstats_asimov_discovery_z_f32, (s: real, b: real), [("s", 1), ("b", 2)]),
    (asimov_discovery_z_unc, rm_physstats_asimov_discovery_z_unc, rm_physstats_asimov_discovery_z_unc_f32, (s: real, b: real, sigma_b: real), [("s", 1), ("b", 2), ("sigma_b", 3)]),
    (asimov_exclusion_z, rm_physstats_asimov_exclusion_z, rm_physstats_asimov_exclusion_z_f32, (s: real, b: real), [("s", 1), ("b", 2)]),
    (normal_sf, rm_physstats_normal_sf, rm_physstats_normal_sf_f32, (z: real), [("z", 1)]),
    (normal_cdf, rm_physstats_normal_cdf, rm_physstats_normal_cdf_f32, (z: real), [("z", 1)]),
    (z_from_p, rm_physstats_z_from_p, rm_physstats_z_from_p_f32, (p: real), [("p", 1)]),
    (p_value_from_q, rm_physstats_p_value_from_q, rm_physstats_p_value_from_q_f32, (q: real), [("q", 1)]),
    (p_value_q_tilde, rm_physstats_p_value_q_tilde, rm_physstats_p_value_q_tilde_f32, (q: real, mu_over_sigma: real), [("q", 1), ("mu_over_sigma", 2)]),
    (cls_from_q, rm_physstats_cls_from_q, rm_physstats_cls_from_q_f32, (q: real, q_asimov: real), [("q", 1), ("q_asimov", 2)]),
    (expected_cls_limit, rm_physstats_expected_cls_limit, rm_physstats_expected_cls_limit_f32, (sigma: real, cl: real, n_sigma: real), [("sigma", 1), ("cl", 2), ("n_sigma", 3)]),
    (gross_vitells_p_global, rm_physstats_gross_vitells_p_global, rm_physstats_gross_vitells_p_global_f32, (q: real, n_ref: real, q_ref: real), [("q", 1), ("n_ref", 2), ("q_ref", 3)]),
    (trials_factor, rm_physstats_trials_factor, rm_physstats_trials_factor_f32, (q: real, n_ref: real, q_ref: real), [("q", 1), ("n_ref", 2), ("q_ref", 3)]),
    (sidak_p_global, rm_physstats_sidak_p_global, rm_physstats_sidak_p_global_f32, (p_local: real, trials: real), [("p_local", 1), ("trials", 2)]),
    (li_ma_z, rm_physstats_li_ma_z, rm_physstats_li_ma_z_f32, (n_on: count, n_off: count, alpha: real), [("n_on", 1), ("n_off", 2), ("alpha", 3)]),
    (onoff_profile_b, rm_physstats_onoff_profile_b, rm_physstats_onoff_profile_b_f32, (n_on: count, n_off: count, tau: real, s: real), [("n_on", 1), ("n_off", 2), ("tau", 3), ("s", 4)]),
    (onoff_q, rm_physstats_onoff_q, rm_physstats_onoff_q_f32, (n_on: count, n_off: count, tau: real, s: real), [("n_on", 1), ("n_off", 2), ("tau", 3), ("s", 4)]),
    (poisson_pmf, rm_physstats_poisson_pmf, rm_physstats_poisson_pmf_f32, (n: count, mu: real), [("n", 1), ("mu", 2)]),
    (poisson_cdf, rm_physstats_poisson_cdf, rm_physstats_poisson_cdf_f32, (n: count, mu: real), [("n", 1), ("mu", 2)]),
    (poisson_sf, rm_physstats_poisson_sf, rm_physstats_poisson_sf_f32, (n: count, mu: real), [("n", 1), ("mu", 2)]),
    (cls_values, rm_physstats_cls_values, rm_physstats_cls_values_f32, (n: count, s: real, b: real), [("n", 1), ("s", 2), ("b", 3)]),
    (cls_upper_limit, rm_physstats_cls_upper_limit, rm_physstats_cls_upper_limit_f32, (n: count, b: real, cl: real), [("n", 1), ("b", 2), ("cl", 3)]),
    (cls_expected_limits, rm_physstats_cls_expected_limits, rm_physstats_cls_expected_limits_f32, (b: real, cl: real), [("b", 1), ("cl", 2)]),
    (discovery_p_value, rm_physstats_discovery_p_value, rm_physstats_discovery_p_value_f32, (n: count, b: real), [("n", 1), ("b", 2)]),
    (lr_discovery_z, rm_physstats_lr_discovery_z, rm_physstats_lr_discovery_z_f32, (n: count, b: real), [("n", 1), ("b", 2)]),
    (discovery_count, rm_physstats_discovery_count, rm_physstats_discovery_count_f32, (b: real, z: real), [("b", 1), ("z", 2)]),
    (fc_acceptance, rm_physstats_fc_acceptance, rm_physstats_fc_acceptance_f32, (mu: real, b: real, cl: real), [("mu", 1), ("b", 2), ("cl", 3)]),
    (fc_interval, rm_physstats_fc_interval, rm_physstats_fc_interval_f32, (n: count, b: real, cl: real, step: real, mu_max: real), [("n", 1), ("b", 2), ("cl", 3), ("step", 4), ("mu_max", 5)]),
    (upper_limit, rm_physstats_upper_limit, rm_physstats_upper_limit_f32, (n: count, cl: real), [("n", 1), ("cl", 2)]),
    (lower_limit, rm_physstats_lower_limit, rm_physstats_lower_limit_f32, (n: count, cl: real), [("n", 1), ("cl", 2)]),
    (central_interval, rm_physstats_central_interval, rm_physstats_central_interval_f32, (n: count, cl: real), [("n", 1), ("cl", 2)]),
}

type Call = fn(&str, &[&str]) -> Option<Result<Obs, String>>;

/// The data rows of a fixture text: row number, function, arguments.
fn rows(text: &str) -> impl Iterator<Item = (usize, &str, Vec<&str>)> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'))
        .skip(1)
        .filter_map(|(i, l)| {
            let mut fields = l.split('\t');
            let function = fields.next()?;
            let args = fields.nth(1)?;
            Some((i + 1, function, args.split(',').collect()))
        })
}

fn replay(file: &str, text: &str, call: Call) -> Result<(), String> {
    let (mut replayed, mut errors, mut skipped) = (0_usize, 0_usize, 0_usize);
    let mut diffs = Vec::new();
    for (line, function, args) in rows(text) {
        match call(function, &args) {
            None => skipped += 1,
            Some(Ok(obs)) => {
                replayed += 1;
                errors += usize::from(obs.code != 0);
            }
            Some(Err(e)) => {
                replayed += 1;
                diffs.push(format!(
                    "{file} line {line} {function}({}): {e}",
                    args.join(",")
                ));
            }
        }
    }
    let _ = writeln!(
        std::io::stderr(),
        "{file}: replayed {replayed} rows, {errors} with an error code, {skipped} skipped"
    );
    if replayed == 0 {
        return Err(format!("{file}: no row was replayed"));
    }
    if diffs.is_empty() {
        Ok(())
    } else {
        let shown: Vec<String> = diffs.iter().take(20).cloned().collect();
        Err(format!(
            "{} differences:\n{}",
            diffs.len(),
            shown.join("\n")
        ))
    }
}

#[test]
fn replay_f64() -> Result<(), String> {
    replay("cases.tsv", F64_ROWS, call_f64)
}

#[test]
fn replay_f32() -> Result<(), String> {
    replay("cases_f32.tsv", F32_ROWS, call_f32)
}

#[test]
fn wrong_core_binding_is_named() {
    let found = rows(F64_ROWS)
        .filter(|(_, function, _)| *function == "normal_sf")
        .filter_map(|(_, _, args)| args.first()?.trim().parse::<f64>().ok())
        .find_map(|z| {
            check(
                "rm_physstats_normal_sf",
                ricemath_phys_stats::normal_cdf(z),
                &[("z", 1)],
                |out, detail| {
                    // SAFETY: `out` and `detail` point to live, separate buffers of the right type.
                    unsafe { capi::rm_physstats_normal_sf(z, out, detail) }
                },
            )
            .err()
        });
    assert!(found.is_some_and(|e| e.contains("rm_physstats_normal_sf")));
}

/// A job of the thread test: a function name, its row arguments and the type.
struct Job<'a> {
    function: &'a str,
    args: Vec<&'a str>,
    wide: bool,
}

fn run_job(job: &Job<'_>) -> Result<Obs, String> {
    let call: Call = if job.wide { call_f64 } else { call_f32 };
    call(job.function, &job.args)
        .unwrap_or_else(|| Err(format!("{}: not in the table", job.function)))
}

#[test]
fn threads_match_the_serial_run() -> Result<(), String> {
    let named = ["asimov_discovery_z", "normal_sf", "poisson_pmf", "li_ma_z"];
    let mut jobs = Vec::new();
    for (text, wide) in [(F64_ROWS, true), (F32_ROWS, false)] {
        for (_, function, args) in rows(text) {
            if named.contains(&function) {
                jobs.push(Job {
                    function,
                    args,
                    wide,
                });
            }
        }
    }
    let serial: Vec<Obs> = jobs.iter().map(run_job).collect::<Result<_, _>>()?;
    let n = jobs.len();
    assert!(n > 0, "no rows for the thread test");
    let (jobs, serial) = (&jobs, &serial);
    let diffs: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..4_usize)
            .map(|t| {
                scope.spawn(move || {
                    let mut diffs = Vec::new();
                    for pass in 0..3_usize {
                        let start = (t * n / 4 + pass * n / 3) % n;
                        for k in 0..n {
                            let i = (start + k) % n;
                            let (Some(job), Some(want)) = (jobs.get(i), serial.get(i)) else {
                                continue;
                            };
                            if run_job(job).as_ref() != Ok(want) {
                                diffs.push(format!(
                                    "thread {t} pass {pass} job {i} ({})",
                                    job.function
                                ));
                            }
                        }
                    }
                    diffs
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| {
                h.join()
                    .unwrap_or_else(|_| vec!["a thread panicked".to_string()])
            })
            .collect()
    });
    let _ = writeln!(
        std::io::stderr(),
        "threads: {n} jobs, {} differences",
        diffs.len()
    );
    if diffs.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} differences:\n{}",
            diffs.len(),
            diffs
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        ))
    }
}

/// Given NaN in input two, when both C precisions are compared with Rust,
/// then `INVALID_INPUT` identifies zero-based argument 1 and preserves outputs.
#[test]
fn second_argument_nan_matches_core() -> Result<(), String> {
    let cases = [
        ("asimov_discovery_z", "b"),
        ("asimov_exclusion_z", "b"),
        ("p_value_q_tilde", "mu_over_sigma"),
        ("cls_from_q", "q_asimov"),
        ("sidak_p_global", "trials"),
        ("poisson_pmf", "mu"),
        ("poisson_cdf", "mu"),
        ("poisson_sf", "mu"),
        ("cls_expected_limits", "cl"),
        ("discovery_p_value", "b"),
        ("lr_discovery_z", "b"),
        ("discovery_count", "z"),
        ("upper_limit", "cl"),
        ("lower_limit", "cl"),
        ("central_interval", "cl"),
    ];
    for call in [call_f64, call_f32] {
        for (name, field) in cases {
            let obs =
                call(name, &["1", "NaN"]).ok_or_else(|| format!("missing binding {name}"))??;
            assert_eq!(
                capi::rm_physstats_error_kind(obs.code),
                capi::RM_PHYSSTATS_INVALID_INPUT,
                "{name}"
            );
            assert_eq!(obs.code / 256 - 1, 1, "{name}");
            assert_eq!(obs.field, field, "{name}");
        }
    }
    Ok(())
}

/// Given finite f32 inputs with overflowing s/b, when all Asimov C exports
/// are compared with Rust, then `NO_VALUE` preserves the output and its details.
#[test]
fn asimov_f32_overflow_matches_core() -> Result<(), String> {
    let signal = f32::MAX.to_string();
    let background = f32::MIN_POSITIVE.to_string();
    for (name, args) in [
        (
            "asimov_discovery_z",
            vec![signal.as_str(), background.as_str()],
        ),
        (
            "asimov_exclusion_z",
            vec![signal.as_str(), background.as_str()],
        ),
        (
            "asimov_discovery_z_unc",
            vec![signal.as_str(), background.as_str(), "0"],
        ),
    ] {
        let obs = call_f32(name, &args).ok_or_else(|| format!("missing binding {name}"))??;
        assert_eq!(obs.code, capi::RM_PHYSSTATS_NO_VALUE, "{name}");
    }
    Ok(())
}

/// Given stale numeric fields or text, when replay compares a successful call,
/// then the diagnostic names the binding even if its status and output agree.
#[test]
fn stale_detail_is_named() {
    for field in 0..9 {
        let result = check::<f64>("stale_detail_binding", Ok(-17.0), &[], |_out, detail| {
            let mut stale = expected_detail(0, "", "");
            match field {
                0 => stale.code = 1,
                1 => stale.set = capi::RM_PHYSSTATS_DETAIL_INDEX,
                2 => stale.expected = 1,
                3 => stale.found = 1,
                4 => stale.index = 1,
                5 => stale.expected_value = 1.0,
                6 => stale.found_value = 1.0,
                7 => stale.field[0] = 1,
                _ => stale.reason[0] = 1,
            }
            // SAFETY: check supplies live, separate storage for the whole detail.
            unsafe { detail.write(stale) };
            capi::RM_PHYSSTATS_OK
        });
        assert!(
            result.is_err_and(|e| e.contains("stale_detail_binding")),
            "field {field}"
        );
    }
}
