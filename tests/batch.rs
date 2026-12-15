//! Given scalar inputs, batch lanes preserve their bits and errors.
mod common;

use ricemath_phys_stats::{
    BatchError, Error, Float, batch_kernel, onoff_profile_b, onoff_profile_b_batch,
};

// Widening f32 values to f64 is exact and preserves signed zero.
fn same<T: Float>(got: Result<T, Error>, want: Result<T, Error>) {
    match (got, want) {
        (Ok(a), Ok(b)) => assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits()),
        (a, b) => assert_eq!(a, b),
    }
}

fn check<T: Float>(on: &[u32], off: &[u32], tau: &[T], signal: &[T]) {
    let mut out = vec![Ok(T::NAN); on.len()];
    onoff_profile_b_batch(on, off, tau, signal, &mut out).unwrap();
    for ((((result, &n), &m), &t), &s) in out.into_iter().zip(on).zip(off).zip(tau).zip(signal) {
        same(result, onoff_profile_b(n, m, t, s));
    }
}

fn fixtures<T: Float>() {
    let (_, rows) = common::cases::<T>().unwrap();
    let selected = rows.iter().filter(|r| r.function == "onoff_profile_b");
    for row in selected.clone() {
        for len in [0, 1, 63, 64, 65, 200] {
            check(
                &vec![row.count(0); len],
                &vec![row.count(1); len],
                &vec![row.arg::<T>(2); len],
                &vec![row.arg::<T>(3); len],
            );
        }
    }
    let mixed: Vec<_> = selected.cycle().take(200).collect();
    check::<T>(
        &mixed.iter().map(|r| r.count(0)).collect::<Vec<_>>(),
        &mixed.iter().map(|r| r.count(1)).collect::<Vec<_>>(),
        &mixed.iter().map(|r| r.arg(2)).collect::<Vec<_>>(),
        &mixed.iter().map(|r| r.arg(3)).collect::<Vec<_>>(),
    );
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
    #[cfg(not(feature = "simd"))]
    assert_eq!(batch_kernel(), "scalar");
    #[cfg(feature = "simd")]
    both_kernels();
}

// Only this test reads the kernel name or sets the hook; other tests compare bits only.
#[cfg(feature = "simd")]
fn both_kernels() {
    let fast = batch_kernel();
    #[cfg(target_arch = "x86_64")]
    assert_eq!(
        fast,
        if std::is_x86_feature_detected!("avx2") {
            "avx2"
        } else {
            "scalar"
        }
    );
    #[cfg(target_arch = "aarch64")]
    assert_eq!(fast, "neon");
    assert!(["avx2", "neon", "scalar"].contains(&fast));
    ricemath_phys_stats::batch::testing::force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    fixtures::<f64>();
    fixtures::<f32>();
    mixed_lanes::<f64>();
    mixed_lanes::<f32>();
    ricemath_phys_stats::batch::testing::force_scalar_kernel(false);
    assert_eq!(batch_kernel(), fast);
}

// Generated lanes: both branches of the solution, and some invalid lanes.
fn mixed_lanes<T: Float>() {
    let mut x = 12345_u64;
    let mut next = move || {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        x >> 33
    };
    for len in [5, 8, 9, 31, 64] {
        let mut cols = (vec![], vec![], vec![], vec![]);
        for _ in 0..len {
            let bad = next() % 11 == 0;
            cols.0.push(if bad {
                2_000_000
            } else {
                u32::try_from(next() % 300).unwrap()
            });
            cols.1.push(u32::try_from(next() % 3000).unwrap());
            cols.2.push(T::from_f64(
                0.01 + f64::from(u32::try_from(next() % 4000).unwrap()) / 100.0,
            ));
            cols.3.push(match next() % 13 {
                0 => T::NAN,
                1 => T::from_f64(-1.0),
                _ => T::from_f64(f64::from(u32::try_from(next() % 100_000).unwrap()) / 100.0),
            });
        }
        check(&cols.0, &cols.1, &cols.2, &cols.3);
    }
}

#[test]
fn mixed_lanes_match_scalar() {
    mixed_lanes::<f64>();
    mixed_lanes::<f32>();
}

fn isolated<T: Float>() {
    for index in [0, 63, 64, 65, 199] {
        for (n, m, t, s) in [
            (10, 20, T::NAN, T::ONE),
            (10, 20, T::INFINITY, T::ONE),
            (10, 20, -T::ONE, T::ONE),
            (10, 20, T::ONE, T::NAN),
            (10, 20, T::ONE, T::INFINITY),
            (10, 20, T::ONE, -T::ONE),
            (10, 20, T::MAX, T::MAX),
            (u32::MAX, 20, T::TWO, T::ONE),
            (10, u32::MAX, T::TWO, T::ONE),
        ] {
            let (mut on, mut off) = ([10; 200], [20; 200]);
            let (mut tau, mut signal) = ([T::TWO; 200], [T::ONE; 200]);
            (on[index], off[index], tau[index], signal[index]) = (n, m, t, s);
            check(&on, &off, &tau, &signal);
        }
    }
}

#[test]
fn isolated_invalid_lanes_preserve_other_lanes() {
    isolated::<f64>();
    isolated::<f32>();
}

fn lengths<T: Float>() {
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
