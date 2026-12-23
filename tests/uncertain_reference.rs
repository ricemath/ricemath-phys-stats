//! Replay of `tests/data/uncertain_reference.tsv` (mpmath, 50 digits, written by
//! `tools/oracle/uncertain_reference.py`) through the `_propagate` forms of the 11 functions of
//! the rest row, at relative tolerance 1e-9; and Given / When / Then tests of the asymptotic
//! `_u` forms: value bits, corner, no-slope point and a fixed-seed Monte Carlo run.

use ricemath_phys_stats::asimov::*;
use ricemath_phys_stats::asymptotic::*;
use ricemath_phys_stats::cls::{cls_upper_limit_propagate, cls_values_propagate};
use ricemath_phys_stats::counting::{discovery_p_value_propagate, lr_discovery_z_propagate};
use ricemath_phys_stats::lee::*;
use ricemath_phys_stats::onoff::{li_ma_z_propagate, onoff_profile_b_propagate, onoff_q_propagate};
use ricemath_phys_stats::uncertain::{Measured, UncertainError};

fn close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-9 * b.abs() + 1e-15,
        "{what}: {a} against {b}"
    );
}

fn row(l: &str) -> (f64, Vec<f64>, Vec<f64>, Vec<&str>) {
    let c: Vec<&str> = l.split('\t').collect();
    let x = c[2].split(';').map(|v| v.parse().unwrap()).collect();
    let g = c[4].split(';').map(|v| v.parse().unwrap()).collect();
    (c[3].parse().unwrap(), x, g, c)
}

#[test]
fn given_reference_table_when_replayed_then_value_and_gradient_agree() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/uncertain_reference.tsv"
    ))
    .unwrap();
    let mut seen = 0;
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let (value, x, grad, c) = row(l);
        let out = c[1].parse::<usize>().unwrap_or(0);
        let (v, g): (f64, Vec<f64>) = match c[0] {
            "asimov_discovery_z" => {
                let p = asimov_discovery_z_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "asimov_exclusion_z" => {
                let p = asimov_exclusion_z_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "asimov_discovery_z_unc" => {
                let a = [x[0], x[1], x[2]];
                let p = asimov_discovery_z_unc_propagate(a, [0.0; 3], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "p_value_from_q" => {
                let p = p_value_from_q_propagate([x[0]], [0.0], None).unwrap()[out].unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "p_value_q_tilde" => {
                let o = p_value_q_tilde_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
                let p = o[out].unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "cls_from_q" => {
                let p = cls_from_q_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "expected_cls_limit" => {
                let a = [x[0], x[1], x[2]];
                let p = expected_cls_limit_propagate(a, [0.0; 3], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "gross_vitells_p_global" => {
                let a = [x[0], x[1], x[2]];
                let p = gross_vitells_p_global_propagate(a, [0.0; 3], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "trials_factor" => {
                let a = [x[0], x[1], x[2]];
                let p = trials_factor_propagate(a, [0.0; 3], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "sidak_p_global" => {
                let p = sidak_p_global_propagate([x[0], x[1]], [0.0; 2], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "li_ma_z" => {
                let (a, b) = c[1].split_once(':').unwrap();
                let (a, b) = (a.parse().unwrap(), b.parse().unwrap());
                let p = li_ma_z_propagate(a, b, [x[0]], [0.0], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "onoff_profile_b" | "onoff_q" => {
                let (a, b) = c[1].split_once(':').unwrap();
                let (a, b) = (a.parse().unwrap(), b.parse().unwrap());
                let p = if c[0] == "onoff_q" {
                    onoff_q_propagate(a, b, [x[0], x[1]], [0.0; 2], None)
                } else {
                    onoff_profile_b_propagate(a, b, [x[0], x[1]], [0.0; 2], None)
                }
                .unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "cls_values" => {
                let (n, o) = c[1].split_once(':').unwrap();
                let p = cls_values_propagate(n.parse().unwrap(), [x[0], x[1]], [0.0; 2], None)
                    .unwrap()[o.parse::<usize>().unwrap()]
                .unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "cls_upper_limit" => {
                let n = c[1].parse().unwrap();
                let p = cls_upper_limit_propagate(n, [x[0], x[1]], [0.0; 2], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "discovery_p_value" => {
                let (n, o) = c[1].split_once(':').unwrap();
                let p = discovery_p_value_propagate(n.parse().unwrap(), [x[0]], [0.0], None)
                    .unwrap()[o.parse::<usize>().unwrap()]
                .unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            "lr_discovery_z" => {
                let p =
                    lr_discovery_z_propagate(c[1].parse().unwrap(), [x[0]], [0.0], None).unwrap();
                (p.output.value, p.gradient.to_vec())
            }
            other => panic!("unknown function {other}"),
        };
        close(v, value, &format!("{} value", c[0]));
        assert_eq!(g.len(), grad.len());
        for (i, (a, b)) in g.iter().zip(&grad).enumerate() {
            close(*a, *b, &format!("{} {} d{i}", c[0], c[2]));
        }
        seen += 1;
    }
    assert!(seen >= 50);
}

/// A fixed-seed normal generator (xorshift and Box-Muller) for the Monte Carlo checks.
struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn sample_sd(f: impl Fn(&mut Rng) -> f64) -> f64 {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let n: u32 = 40_000;
    let v: Vec<f64> = (0..n).map(|_| f(&mut rng)).collect();
    let mean = v.iter().sum::<f64>() / f64::from(n);
    (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / f64::from(n - 1)).sqrt()
}

#[test]
fn given_bits_when_u_runs_then_value_equals_plain_and_exact_gives_zero() {
    let q = Measured::new(3.0_f64, 0.2).unwrap();
    let m = Measured::new(2.0_f64, 0.1).unwrap();
    let [p, z] = p_value_from_q_u(q).unwrap();
    let plain = p_value_from_q(3.0_f64).unwrap();
    assert_eq!(p.unwrap().value.to_bits(), plain[0].to_bits());
    assert_eq!(z.unwrap().value.to_bits(), plain[1].to_bits());
    let [p, _] = p_value_q_tilde_u(q, m).unwrap();
    assert_eq!(
        p.unwrap().value.to_bits(),
        p_value_q_tilde(3.0_f64, 2.0).unwrap()[0].to_bits()
    );
    let r = cls_from_q_u(Measured::exact(2.0_f64), Measured::exact(6.0)).unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = expected_cls_limit_u(
        Measured::exact(1.0_f64),
        Measured::exact(0.95),
        Measured::exact(1.0),
    )
    .unwrap();
    assert_eq!(r.std_dev, 0.0);
    let r = Measured::new(2.0_f32, 0.1).unwrap();
    let f = cls_from_q_u(r, Measured::exact(6.0_f32)).unwrap();
    assert_eq!(
        f.value.to_bits(),
        cls_from_q(2.0_f32, 6.0).unwrap().to_bits()
    );
}

#[test]
fn given_q_at_zero_when_u_runs_then_slope_is_unavailable_unless_exact() {
    let r = p_value_from_q_u(Measured::new(0.0_f64, 0.5).unwrap());
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let [p, z] = p_value_from_q_u(Measured::exact(0.0_f64)).unwrap();
    assert_eq!(p.unwrap().std_dev, 0.0);
    assert_eq!(z.unwrap().std_dev, 0.0);
    let [p, _] = p_value_from_q_propagate([0.0_f64], [0.0], None).unwrap();
    assert!(p.is_err());
    // A nominal point inside the range near the edge gives the result with near_limit.
    let [_, z] = p_value_from_q_u(Measured::new(0.5_f64, 0.5).unwrap()).unwrap();
    assert!(z.unwrap().warning.is_some());
    let r = cls_from_q_u(Measured::new(0.0_f64, 0.1).unwrap(), Measured::exact(4.0));
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
    let r = cls_from_q_u(Measured::exact(1.0_f64), Measured::new(0.0, 0.1).unwrap());
    assert!(matches!(r, Err(UncertainError::Unavailable(_))));
}

#[test]
fn given_q_tilde_seam_when_u_runs_then_corner_is_near_limit_and_matches_monte_carlo() {
    // Seam at q = m^2 = 4; q is 4.05 with std_dev 0.15, m is 2 with std_dev 0.05, correlated 0.5.
    let corr = [[1.0, 0.5], [0.5, 1.0]];
    let (q0, m0, uq, um) = (4.03_f64, 2.0_f64, 0.08_f64, 0.03_f64);
    let [_, z] = p_value_q_tilde_propagate([q0, m0], [uq, um], Some(&corr)).unwrap();
    let z = z.unwrap();
    assert!(z.output.warning.is_some());
    let mc = sample_sd(|r| {
        let a = r.normal();
        let b = 0.5 * a + (0.75_f64).sqrt() * r.normal();
        p_value_q_tilde(q0 + uq * a, m0 + um * b).unwrap()[1]
    });
    assert!(z.output.std_dev >= 0.99 * mc, "{} {mc}", z.output.std_dev);
    let [p, _] = p_value_q_tilde_propagate([q0, m0], [uq, um], Some(&corr)).unwrap();
    let mcp = sample_sd(|r| {
        let a = r.normal();
        let b = 0.5 * a + (0.75_f64).sqrt() * r.normal();
        p_value_q_tilde(q0 + uq * a, m0 + um * b).unwrap()[0]
    });
    let ps = p.unwrap().output.std_dev;
    assert!(ps >= 0.99 * mcp, "{ps} {mcp}");
}

#[test]
fn given_smooth_functions_when_u_runs_then_std_dev_matches_monte_carlo() {
    let (q0, a0, uq, ua) = (2.0_f64, 6.0_f64, 0.1_f64, 0.3_f64);
    let r = cls_from_q_u(
        Measured::new(q0, uq).unwrap(),
        Measured::new(a0, ua).unwrap(),
    )
    .unwrap();
    let mc = sample_sd(|g| cls_from_q(q0 + uq * g.normal(), a0 + ua * g.normal()).unwrap());
    assert!((r.std_dev / mc - 1.0).abs() < 0.03, "{} {mc}", r.std_dev);
    let e = expected_cls_limit_u(
        Measured::new(1.0_f64, 0.05).unwrap(),
        Measured::new(0.95_f64, 0.01).unwrap(),
        Measured::new(1.0_f64, 0.1).unwrap(),
    )
    .unwrap();
    let mc = sample_sd(|g| {
        expected_cls_limit(
            1.0 + 0.05 * g.normal(),
            0.95 + 0.01 * g.normal(),
            1.0 + 0.1 * g.normal(),
        )
        .unwrap()
    });
    assert!((e.std_dev / mc - 1.0).abs() < 0.03, "{} {mc}", e.std_dev);
    // near the limit of cl: warning, not a failure.
    let w = expected_cls_limit_u(
        Measured::exact(1.0_f64),
        Measured::new(0.99_f64, 0.01).unwrap(),
        Measured::exact(0.0),
    )
    .unwrap();
    assert!(w.warning.is_some());
}
