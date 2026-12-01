//! Proof that the replay helper rejects wrong results: a small relative error, a value for an
//! error row, a wrong input name, and the textbook form of the Poisson probability in f32.

mod common;

use ricemath_phys_stats::poisson::poisson_pmf;
use ricemath_phys_stats::{Error, Float};

#[test]
fn a_relative_error_of_1e_12_fails() {
    let r = common::replay::<f64, _>("poisson_pmf", |c| {
        poisson_pmf::<f64>(c.count(0), c.arg(1)).map(|p| vec![p * (1.0 + 1e-12)])
    });
    assert!(r.is_err_and(|e| e.contains("failed rows")));
}

#[test]
fn a_value_for_an_error_row_fails() {
    let r = common::replay::<f64, _>("poisson_pmf", |c| {
        Ok(vec![poisson_pmf(c.count(0), c.arg(1)).unwrap_or(1.0)])
    });
    assert!(r.is_err_and(|e| e.contains("expected")));
}

#[test]
fn a_wrong_input_name_fails() {
    let r = common::replay::<f32, _>("poisson_pmf", |c| {
        let p = poisson_pmf(c.count(0), c.arg::<f32>(1)).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })?;
        Ok(vec![p])
    });
    assert!(r.is_err_and(|e| e.contains("InvalidInput")));
}

/// The textbook form `exp(n ln mu - mu - ln n!)` in f32 fails the rows of large counts; the
/// saddle-point form of the seed passes them.
#[test]
fn the_textbook_poisson_form_fails_in_f32() {
    let naive = common::replay::<f32, _>("poisson_pmf", |c| {
        let (n, mu) = (c.count(0), c.arg::<f32>(1));
        let p = poisson_pmf(n, mu)?;
        if n < 1000 || mu <= 0.0 {
            return Ok(vec![p]);
        }
        let x = f32::from_f64(f64::from(n));
        Ok(vec![(x * mu.ln() - mu - libm::lgammaf(x + 1.0)).exp()])
    });
    assert!(naive.is_err_and(|e| e.contains("route O")));
}
