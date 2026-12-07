//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/cases.tsv` (f64) or
//! `cases_f32.tsv` (f32). A row checks one component (`index`) of the result vector of one case.
//! The checks of the routes O and X are written in the header of each fixture file and in the
//! doc of [`replay`]. The helper collects every failed check and returns them as an `Err` with
//! the text `failed rows`; a test unwraps the result. Route P is in the test files.
//! `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|case| -> Result<Vec<T>, Error>` that returns
//! the whole result vector of the case. The accessors of [`Case`] give the inputs of column
//! `args`: [`Case::arg`] (a float, in the type) and [`Case::count`] (a count, `u32`).
//! [`counts`] converts a result of counts to the type. Examples:
//! `|c| Ok(vec![poisson_sf(c.count(0), c.arg(1))?])` and
//! `|c| Ok(central_interval(c.count(0), c.arg(1))?.to_vec())`.
//!
//! The helper uses no `panic!`, no `unwrap` and no indexing, so it compiles under the lint
//! tables also outside a test (an example can include it with `#[path]`).

use std::fs;
use std::path::PathBuf;

use ricemath_phys_stats::{Error, Float};

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// One row of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Case {
    /// Column `function`.
    pub(crate) function: String,
    /// Column `case`: the name of the case.
    pub(crate) label: String,
    args: Vec<String>,
    /// Column `index`: the component of the result that the row checks.
    pub(crate) index: usize,
    /// Column `error`: `-` or the error that the row must give.
    pub(crate) error: String,
    /// Column `o`: the oracle value (NaN for an error row).
    pub(crate) o: f64,
    scale: f64,
    k: f64,
    x: Option<f64>,
}

fn num(field: &str) -> Result<f64, String> {
    if field == "-" {
        return Ok(f64::NAN);
    }
    field
        .parse()
        .map_err(|e| format!("bad number {field:?}: {e}"))
}

impl Case {
    /// The float argument `i` of column `args`, in the type (NaN when missing).
    pub(crate) fn arg<T: Float>(&self, i: usize) -> T {
        T::from_f64(
            self.args
                .get(i)
                .and_then(|a| a.parse().ok())
                .unwrap_or(f64::NAN),
        )
    }

    /// The count argument `i` of column `args` (`u32::MAX` when missing or not a count).
    pub(crate) fn count(&self, i: usize) -> u32 {
        self.args
            .get(i)
            .and_then(|a| a.parse().ok())
            .unwrap_or(u32::MAX)
    }
}

/// A result of counts as values of the type (exact for the counts of the fixtures).
pub(crate) fn counts<T: Float>(n: &[u32]) -> Vec<T> {
    n.iter().map(|&k| T::from_u32(k)).collect()
}

fn fixture_text(name: &str) -> Result<String, String> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// One row from its fields.
pub(crate) fn parse_row(line: &str) -> Result<Case, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let [function, label, args, index, error, o, scale, k, x] = f.as_slice() else {
        return Err(format!("bad row {line:?}"));
    };
    Ok(Case {
        function: (*function).to_string(),
        label: (*label).to_string(),
        args: if *args == "-" {
            Vec::new()
        } else {
            args.split(',').map(str::to_string).collect()
        },
        index: index
            .parse()
            .map_err(|e| format!("bad index {index:?}: {e}"))?,
        error: (*error).to_string(),
        o: num(o)?,
        scale: num(scale)?,
        k: num(k)?,
        x: if *x == "-" { None } else { Some(num(x)?) },
    })
}

/// Reads `tests/fixtures/cases.tsv` (f64) or `cases_f32.tsv` (f32).
pub(crate) fn cases<T: Float>() -> Result<(String, Vec<Case>), String> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "cases.tsv"
    } else {
        "cases_f32.tsv"
    };
    let text = fixture_text(name)?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = lines
        .next()
        .ok_or_else(|| format!("{name}: no column line"))?;
    if columns != "function\tcase\targs\tindex\terror\to\tscale\tk\tx" {
        return Err(format!("{name}: columns {columns:?}"));
    }
    let mut out = Vec::new();
    for l in lines {
        let c = parse_row(l).map_err(|e| format!("{name}: {e}"))?;
        // Every accessor reads every row once: a row that the accessors cannot read shows here.
        let _ = (c.arg::<T>(0), c.count(0), counts::<T>(&[c.count(0)]));
        out.push(c);
    }
    Ok((name.to_string(), out))
}

/// True when `got` is the error that the column `error` names.
fn error_matches(want: &str, got: &Error) -> bool {
    match want.strip_prefix("InvalidInput:") {
        Some(w) => matches!(got, Error::InvalidInput { name, .. } if *name == w),
        None => want == "NoValue" && matches!(got, Error::NoValue { .. }),
    }
}

/// Checks one value row against the result vector of its case.
fn check_value<T: Float>(
    c: &Case,
    values: &[T],
    at: &str,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    let Some(y) = values.get(c.index).map(|v| v.to_f64()) else {
        failures.push(format!("{at}: no value {}", c.index));
        return;
    };
    let unit = T::EPSILON.to_f64() * c.scale;
    let bound = c.k * unit;
    let err = (y - c.o).abs();
    if unit > 0.0 {
        report.worst = report.worst.max(err / unit);
    }
    if err.is_nan() || err > bound {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {:e}, error {err:e}, bound {bound:e}",
            c.o
        ));
    }
    if let Some(x) = c.x {
        report.x_rows += 1;
        let dx = (y - x).abs();
        if dx.is_nan() || dx > bound + (x - c.o).abs() {
            failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
        }
    }
}

/// Replays every row of `function` through `f(case)`, which gives the whole result vector of
/// the case (the row checks `values[index]`). The result of a case is computed once for all
/// its rows.
///
/// - Column `error` not `-`: `f` must return that error (`NoValue`, or `InvalidInput` with the
///   name after the colon).
/// - Route O: `|y - o| <= k * eps * scale`, `eps` the `EPSILON` of `T` (a row with scale 0 must
///   give `o` exactly).
/// - Route X, where the row has an `x`: `|y - x| <= k * eps * scale + |x - o|`.
///
/// # Errors
///
/// The text `<file>: <n> failed rows:` and one line for each failed check; or a text that
/// names a fixture file that cannot be read.
pub(crate) fn replay<T, F>(function: &str, f: F) -> Result<Report, String>
where
    T: Float,
    F: Fn(&Case) -> Result<Vec<T>, Error>,
{
    let (name, all) = cases::<T>()?;
    replay_cases(&name, &all, function, f)
}

/// Replay supplied generated rows using the same route O and X checks as the fixtures.
///
/// # Errors
///
/// Returns the failed checks, or an error when the function has no rows.
pub(crate) fn replay_cases<T, F>(
    name: &str,
    all: &[Case],
    function: &str,
    f: F,
) -> Result<Report, String>
where
    T: Float,
    F: Fn(&Case) -> Result<Vec<T>, Error>,
{
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: Option<(String, Result<Vec<T>, Error>)> = None;
    for c in all.iter().filter(|c| c.function == function) {
        report.rows += 1;
        let at = format!("{name} {function} {} index={}", c.label, c.index);
        if last.as_ref().is_none_or(|(l, _)| *l != c.label) {
            last = Some((c.label.clone(), f(c)));
        }
        let Some((_, got)) = last.as_ref() else {
            continue;
        };
        if c.error != "-" {
            report.error_rows += 1;
            if !got.as_ref().is_err_and(|e| error_matches(&c.error, e)) {
                failures.push(format!("{at}: expected {}, got {got:?}", c.error));
            }
            continue;
        }
        match got {
            Ok(values) => check_value(c, values, &at, &mut report, &mut failures),
            Err(e) => failures.push(format!("{at}: expected {:e}, got the error {e:?}", c.o)),
        }
    }
    if report.rows == 0 {
        return Err(format!("{name}: no rows of {function}"));
    }
    if failures.is_empty() {
        Ok(report)
    } else {
        Err(format!(
            "{name}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        ))
    }
}
