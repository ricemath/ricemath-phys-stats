//! Given scalar inputs, batch lanes preserve their bits and errors.
mod common;

use ricemath_phys_stats::{
    BatchError, Error, Float, batch_kernel, onoff_profile_b, onoff_profile_b_batch,
};

trait Bits: Float {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn same<T: Bits>(got: Result<T, Error>, want: Result<T, Error>) {
    match (got, want) {
        (Ok(a), Ok(b)) => assert_eq!(a.bits(), b.bits()),
        (a, b) => assert_eq!(a, b),
    }
}

fn fixtures<T: Bits>() {
    let (_, rows) = common::cases::<T>().unwrap();
    for row in rows.iter().filter(|r| r.function == "onoff_profile_b") {
        let (on, off, tau, signal) = (row.count(0), row.count(1), row.arg::<T>(2), row.arg::<T>(3));
        for len in [0, 1, 63, 64, 65, 200] {
            let mut out = vec![Ok(T::NAN); len];
            onoff_profile_b_batch(
                &vec![on; len],
                &vec![off; len],
                &vec![tau; len],
                &vec![signal; len],
                &mut out,
            )
            .unwrap();
            for lane in out {
                same(lane, onoff_profile_b(on, off, tau, signal));
            }
        }
    }
    let selected: Vec<_> = rows
        .iter()
        .filter(|r| r.function == "onoff_profile_b")
        .cycle()
        .take(200)
        .collect();
    let on: Vec<_> = selected.iter().map(|r| r.count(0)).collect();
    let off: Vec<_> = selected.iter().map(|r| r.count(1)).collect();
    let tau: Vec<T> = selected.iter().map(|r| r.arg(2)).collect();
    let signal: Vec<T> = selected.iter().map(|r| r.arg(3)).collect();
    let mut out = vec![Ok(T::ZERO); 200];
    onoff_profile_b_batch(&on, &off, &tau, &signal, &mut out).unwrap();
    for (result, row) in out.into_iter().zip(selected) {
        same(
            result,
            onoff_profile_b(row.count(0), row.count(1), row.arg(2), row.arg(3)),
        );
    }
    let report = common::replay::<T, _>("onoff_profile_b", |c| {
        let mut out = [Ok(T::ZERO)];
        onoff_profile_b_batch(
            &[c.count(0)],
            &[c.count(1)],
            &[c.arg(2)],
            &[c.arg(3)],
            &mut out,
        )
        .unwrap();
        let [value] = out;
        Ok(vec![value?])
    })
    .unwrap();
    assert_eq!((report.rows, report.error_rows), (11, 2));
}

#[test]
fn fixture_lanes_match_scalar_f64_and_f32() {
    fixtures::<f64>();
    fixtures::<f32>();
    assert_eq!(batch_kernel(), "scalar");
}

fn isolated<T: Bits>() {
    for index in [0, 63, 64, 65, 199] {
        for (bad_tau, bad_signal) in [
            (T::NAN, T::ONE),
            (T::INFINITY, T::ONE),
            (-T::ONE, T::ONE),
            (T::ONE, T::NAN),
            (T::ONE, T::INFINITY),
            (T::ONE, -T::ONE),
            (T::MAX, T::MAX),
        ] {
            let mut tau = [T::TWO; 200];
            let mut signal = [T::ONE; 200];
            tau[index] = bad_tau;
            signal[index] = bad_signal;
            let mut out = [Ok(T::ZERO); 200];
            onoff_profile_b_batch(&[10; 200], &[20; 200], &tau, &signal, &mut out).unwrap();
            for ((result, t), s) in out.into_iter().zip(tau).zip(signal) {
                same(result, onoff_profile_b(10, 20, t, s));
            }
        }
        for bad_on in [true, false] {
            let mut on = [10; 200];
            let mut off = [20; 200];
            if bad_on {
                on[index] = u32::MAX;
            } else {
                off[index] = u32::MAX;
            }
            let mut out = [Ok(T::ZERO); 200];
            onoff_profile_b_batch(&on, &off, &[T::TWO; 200], &[T::ONE; 200], &mut out).unwrap();
            for ((result, n), m) in out.into_iter().zip(on).zip(off) {
                same(result, onoff_profile_b(n, m, T::TWO, T::ONE));
            }
        }
    }
}

#[test]
fn isolated_invalid_lanes_preserve_other_lanes() {
    isolated::<f64>();
    isolated::<f32>();
}

fn lengths<T: Bits>() {
    for len in [0, 1, 3] {
        for field in ["n_off", "tau", "s", "out"] {
            let on = [10; 2];
            let off = vec![20; if field == "n_off" { len } else { 2 }];
            let tau = vec![T::TWO; if field == "tau" { len } else { 2 }];
            let signal = vec![T::ONE; if field == "s" { len } else { 2 }];
            let mut out = vec![Ok(T::NAN); if field == "out" { len } else { 2 }];
            assert_eq!(
                onoff_profile_b_batch(&on, &off, &tau, &signal, &mut out),
                Err(BatchError::LengthMismatch {
                    name: field,
                    expected: 2,
                    found: len
                })
            );
            for value in out {
                assert_eq!(value.unwrap().to_f64().to_bits(), T::NAN.to_f64().to_bits());
            }
        }
    }
    let mut out = [Ok(T::ONE); 1];
    assert_eq!(
        onoff_profile_b_batch(&[], &[0], &[T::ONE], &[T::ZERO], &mut out),
        Err(BatchError::LengthMismatch {
            name: "n_off",
            expected: 0,
            found: 1
        })
    );
    same(out[0], Ok(T::ONE));
}

#[test]
fn wrong_lengths_write_nothing() {
    lengths::<f64>();
    lengths::<f32>();
}
