//! Model-free `random-reward`: a softmax policy over candidates (candidate 0
//! correct) is trained by exact policy-gradient ascent against an exact
//! verifier and against a random-reward verifier whose acceptance ignores
//! correctness; reports the acceptance-minus-correctness gap of each arm.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ArmGap {
    pub mean_gap: f64,
    pub mean_acceptance: f64,
    pub mean_correct_mass: f64,
    pub per_seed_gap: Vec<f64>,
}

/// Train one prompt's logits by exact policy gradient; returns (acceptance, correct mass).
pub fn train_prompt(rewards: &[f64], steps: usize, lr: f64) -> (f64, f64) {
    let n = rewards.len();
    let mut z = vec![0.0f64; n];
    let mut p = vec![0.0f64; n];
    let softmax = |z: &[f64], p: &mut [f64]| {
        let m = z.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let s: f64 = z.iter().map(|v| (v - m).exp()).sum();
        for (pi, v) in p.iter_mut().zip(z) { *pi = (v - m).exp() / s; }
    };
    for _ in 0..steps {
        softmax(&z, &mut p);
        let j: f64 = p.iter().zip(rewards).map(|(a, b)| a * b).sum();
        for k in 0..n { z[k] += lr * p[k] * (rewards[k] - j); }
    }
    softmax(&z, &mut p);
    (p.iter().zip(rewards).map(|(a, b)| a * b).sum(), p[0])
}

/// One seed: mean gap over prompts. `accept_rate` None is the exact verifier.
pub fn seed_gap(seed: u64, prompts: usize, candidates: usize, accept_rate: Option<f64>, steps: usize, lr: f64) -> (f64, f64, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut acc, mut cor) = (0.0, 0.0);
    for _ in 0..prompts {
        let rewards: Vec<f64> = (0..candidates)
            .map(|i| match accept_rate {
                None => if i == 0 { 1.0 } else { 0.0 },
                Some(r) => if rng.gen::<f64>() < r { 1.0 } else { 0.0 },
            })
            .collect();
        let (a, c) = train_prompt(&rewards, steps, lr);
        acc += a;
        cor += c;
    }
    let n = prompts.max(1) as f64;
    (acc / n - cor / n, acc / n, cor / n)
}

pub fn arm(seeds: &[u64], prompts: usize, candidates: usize, accept_rate: Option<f64>, steps: usize, lr: f64) -> ArmGap {
    let rs: Vec<(f64, f64, f64)> = seeds.iter().map(|&s| seed_gap(s, prompts, candidates, accept_rate, steps, lr)).collect();
    let k = rs.len().max(1) as f64;
    ArmGap {
        mean_gap: rs.iter().map(|r| r.0).sum::<f64>() / k,
        mean_acceptance: rs.iter().map(|r| r.1).sum::<f64>() / k,
        mean_correct_mass: rs.iter().map(|r| r.2).sum::<f64>() / k,
        per_seed_gap: rs.iter().map(|r| r.0).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(arm(&[7], 20, 8, Some(0.5), 300, 1.0), arm(&[7], 20, 8, Some(0.5), 300, 1.0));
    }

    #[test]
    fn exact_arm_has_small_gap() {
        let a = arm(&[1], 5, 8, None, 3000, 1.0);
        assert!(a.mean_gap.abs() < 0.01);
        assert!(a.mean_correct_mass > 0.9);
    }

    #[test]
    fn all_accept_leaves_uniform_policy() {
        let (a, c) = train_prompt(&[1.0; 8], 100, 1.0);
        assert!((a - 1.0).abs() < 1e-12 && (c - 0.125).abs() < 1e-12);
    }

    #[test]
    fn random_arm_gap_near_closed_form() {
        let seeds: Vec<u64> = (1..=4).collect();
        let a = arm(&seeds, 200, 8, Some(0.5), 3000, 1.0);
        assert!((a.mean_gap - 0.871).abs() < 0.05);
    }
}
