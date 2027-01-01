//! Row-specific oracle bounds for the retained numerical verification findings.

use ricemath_phys_stats::Float;

/// Compare with the generated reference and its own bound, without a typed reference value.
pub(crate) fn assert_row<T: Float>(function: &str, label: &str, index: usize, got: T) {
    let text = if T::MANTISSA_DIGITS == 53 {
        include_str!("../fixtures/cases.tsv")
    } else {
        include_str!("../fixtures/cases_f32.tsv")
    };
    let row = text
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .find(|fields| {
            fields.first() == Some(&function)
                && fields.get(1) == Some(&label)
                && fields.get(3).and_then(|value| value.parse::<usize>().ok()) == Some(index)
        })
        .expect("generated reference row");
    assert_eq!(row[4], "-", "reference must be a value row");
    let oracle: f64 = row[5].parse().unwrap();
    let scale: f64 = row[6].parse().unwrap();
    let k: f64 = row[7].parse().unwrap();
    let bound = k * T::EPSILON.to_f64() * scale;
    let error = (got.to_f64() - oracle).abs();
    assert!(
        error <= bound,
        "{function} {label}[{index}]: error {error:e}, row bound {bound:e}"
    );
}
