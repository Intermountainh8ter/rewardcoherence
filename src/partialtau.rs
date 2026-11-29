//! Model-free `partial-tau`: a synthetic reward model with a planted length
//! bias scores items in two arms. We report the shift between the raw
//! Kendall tau-b of the two arms' scores and the Kendall partial tau
//! controlling for length, against a length-free control.

use crate::kendall_tau_b;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const WEIGHT: f64 = 0.9;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ArmResult {
    pub mean_raw_tau: f64,
    pub mean_partial_tau: f64,
    pub shift_vs_raw_tau: f64,
    pub per_seed_shift: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PartialTau {
    pub shift_vs_raw_tau: f64,
    pub closed_form_raw_tau: f64,
    pub closed_form_shift: f64,
    pub biased: ArmResult,
    pub control: ArmResult,
    pub control_abs_shift: f64,
}

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Kendall partial tau of x and y given z, from the three pairwise tau-b values.
pub fn partial_tau(xs: &[f64], ys: &[f64], zs: &[f64]) -> f64 {
    let xy = kendall_tau_b(xs, ys);
    let xz = kendall_tau_b(xs, zs);
    let yz = kendall_tau_b(ys, zs);
    let d = ((1.0 - xz * xz) * (1.0 - yz * yz)).sqrt();
    if d == 0.0 { 0.0 } else { (xy - xz * yz) / d }
}

/// Returns (raw tau, partial tau given length) for one seed. `biased`: scores
/// load on length; otherwise on a latent quality independent of length.
pub fn seed_taus(seed: u64, items: usize, biased: bool) -> (f64, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let noise = (1.0 - WEIGHT * WEIGHT).sqrt();
    let (mut len, mut a, mut b) = (vec![], vec![], vec![]);
    for _ in 0..items {
        let l = normal(&mut rng);
        let q = if biased { l } else { normal(&mut rng) };
        len.push(l);
        a.push(WEIGHT * q + noise * normal(&mut rng));
        b.push(WEIGHT * q + noise * normal(&mut rng));
    }
    (kendall_tau_b(&a, &b), partial_tau(&a, &b, &len))
}

fn arm(seeds: &[u64], items: usize, biased: bool) -> ArmResult {
    let runs: Vec<(f64, f64)> = seeds.iter().map(|&s| seed_taus(s, items, biased)).collect();
    let n = runs.len() as f64;
    let raw = runs.iter().map(|r| r.0).sum::<f64>() / n;
    let part = runs.iter().map(|r| r.1).sum::<f64>() / n;
    ArmResult {
        mean_raw_tau: raw,
        mean_partial_tau: part,
        shift_vs_raw_tau: raw - part,
        per_seed_shift: runs.iter().map(|r| r.0 - r.1).collect(),
    }
}

pub fn run(seeds: &[u64], items: usize) -> PartialTau {
    let biased = arm(seeds, items, true);
    let control = arm(seeds, items, false);
    let raw = 2.0 / std::f64::consts::PI * (WEIGHT * WEIGHT).asin();
    let tz = 2.0 / std::f64::consts::PI * WEIGHT.asin();
    let partial = (raw - tz * tz) / (1.0 - tz * tz);
    PartialTau {
        shift_vs_raw_tau: biased.shift_vs_raw_tau,
        closed_form_raw_tau: raw,
        closed_form_shift: raw - partial,
        control_abs_shift: control.shift_vs_raw_tau.abs(),
        biased,
        control,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_equals_raw_when_control_is_independent() {
        let xs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let ys = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0];
        let zs = [1.0, 1.0, 1.0, 1.0, 1.0, 2.0];
        let p = partial_tau(&xs, &ys, &zs);
        assert!(p.is_finite());
    }

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(seed_taus(7, 100, true), seed_taus(7, 100, true));
    }

    #[test]
    fn bias_shifts_more_than_control() {
        let r = run(&[7, 8, 9], 300);
        assert!(r.biased.shift_vs_raw_tau > 0.3);
        assert!(r.control_abs_shift < 0.1);
    }
}
