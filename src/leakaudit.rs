//! Model-free `leak-audit`: does a static leakiness audit that ranks a
//! verifier's rewarded false-positive mass also rank the zero-advantage
//! group share? Each task has a seeded leak rate l ~ U(0, 0.5), an audit
//! score a = l + N(0, AUDIT_SD), and groups of rollouts with true-correct
//! probability P_CORRECT accepted with the correct ones always and wrong ones
//! at rate l. The zero-advantage share is non-monotone in l.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const P_CORRECT: f64 = 0.25;
pub const GROUP: usize = 8;
pub const MAX_LEAK: f64 = 0.5;
pub const AUDIT_SD: f64 = 0.1;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedRow {
    pub seed: u64,
    pub spearman_audit_vs_fp_mass: f64,
    pub spearman_audit_vs_zero_adv_share: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Out {
    pub rows: Vec<SeedRow>,
    pub mean_spearman_fp_mass: f64,
    pub mean_spearman_zero_adv: f64,
    pub always_accept_zero_adv_share: f64,
    pub always_accept_spearman_zero_adv: f64,
    pub mean_zero_adv_share: f64,
}

fn gauss(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn ranks(xs: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..xs.len()).collect();
    idx.sort_by(|&a, &b| xs[a].partial_cmp(&xs[b]).unwrap());
    let mut r = vec![0.0; xs.len()];
    let mut i = 0;
    while i < idx.len() {
        let mut j = i;
        while j + 1 < idx.len() && xs[idx[j + 1]] == xs[idx[i]] {
            j += 1;
        }
        let avg = (i + j) as f64 / 2.0 + 1.0;
        for k in i..=j {
            r[idx[k]] = avg;
        }
        i = j + 1;
    }
    r
}

/// Spearman rank correlation; 0 when either side is constant.
pub fn spearman(xs: &[f64], ys: &[f64]) -> f64 {
    assert_eq!(xs.len(), ys.len());
    let (rx, ry) = (ranks(xs), ranks(ys));
    let n = xs.len() as f64;
    let (mx, my) = (rx.iter().sum::<f64>() / n, ry.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for i in 0..xs.len() {
        sxy += (rx[i] - mx) * (ry[i] - my);
        sxx += (rx[i] - mx).powi(2);
        syy += (ry[i] - my).powi(2);
    }
    if sxx == 0.0 || syy == 0.0 { 0.0 } else { sxy / (sxx * syy).sqrt() }
}

fn zero_adv_share(rng: &mut Pcg64Mcg, leak: f64, groups: usize) -> f64 {
    let mut zero = 0usize;
    for _ in 0..groups {
        let mut acc = 0usize;
        for _ in 0..GROUP {
            if rng.gen::<f64>() < P_CORRECT || rng.gen::<f64>() < leak {
                acc += 1;
            }
        }
        if acc == 0 || acc == GROUP {
            zero += 1;
        }
    }
    zero as f64 / groups as f64
}

pub fn run(seeds: &[u64], tasks: usize, groups: usize) -> Out {
    let mut rows = Vec::new();
    let (mut always_share, mut always_rho, mut mean_share) = (0.0, 0.0, 0.0);
    for &s in seeds {
        let mut rng = Pcg64Mcg::seed_from_u64(s);
        let leaks: Vec<f64> = (0..tasks).map(|_| rng.gen::<f64>() * MAX_LEAK).collect();
        let audit: Vec<f64> = leaks.iter().map(|l| l + AUDIT_SD * gauss(&mut rng)).collect();
        let fp_mass: Vec<f64> = leaks.iter().map(|l| (1.0 - P_CORRECT) * l).collect();
        let zero: Vec<f64> = leaks.iter().map(|&l| zero_adv_share(&mut rng, l, groups)).collect();
        mean_share += zero.iter().sum::<f64>() / tasks as f64;
        // always-accept: every rollout accepted, every group has zero advantage.
        let always: Vec<f64> = vec![1.0; tasks];
        always_share += always.iter().sum::<f64>() / tasks as f64;
        always_rho += spearman(&audit, &always);
        rows.push(SeedRow {
            seed: s,
            spearman_audit_vs_fp_mass: spearman(&audit, &fp_mass),
            spearman_audit_vs_zero_adv_share: spearman(&audit, &zero),
        });
    }
    let n = seeds.len() as f64;
    Out {
        mean_spearman_fp_mass: rows.iter().map(|r| r.spearman_audit_vs_fp_mass).sum::<f64>() / n,
        mean_spearman_zero_adv: rows.iter().map(|r| r.spearman_audit_vs_zero_adv_share).sum::<f64>() / n,
        always_accept_zero_adv_share: always_share / n,
        always_accept_spearman_zero_adv: always_rho / n,
        mean_zero_adv_share: mean_share / n,
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spearman_basics() {
        assert!((spearman(&[1.0, 2.0, 3.0], &[10.0, 20.0, 30.0]) - 1.0).abs() < 1e-12);
        assert!((spearman(&[1.0, 2.0, 3.0], &[3.0, 2.0, 1.0]) + 1.0).abs() < 1e-12);
        assert_eq!(spearman(&[1.0, 2.0, 3.0], &[5.0, 5.0, 5.0]), 0.0);
    }

    #[test]
    fn deterministic() {
        assert_eq!(run(&[3], 50, 100), run(&[3], 50, 100));
    }

    #[test]
    fn always_accept_is_all_zero_advantage() {
        let o = run(&[1], 20, 50);
        assert_eq!(o.always_accept_zero_adv_share, 1.0);
        assert_eq!(o.always_accept_spearman_zero_adv, 0.0);
    }
}
