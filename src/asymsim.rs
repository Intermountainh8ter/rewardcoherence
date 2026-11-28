//! Model-free `asym-sim`: a softmax policy over candidate outputs per prompt,
//! trained by exact policy-gradient ascent against a fixed deterministic
//! verifier. Candidate 0 is correct, the rest are wrong. The false-positive
//! arm accepts each wrong output with probability `error_rate` (fixed per
//! cell); the false-negative arm rejects the correct output with probability
//! `error_rate`. Reports acceptance minus correctness of the trained policy.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const STEPS: usize = 3000;
pub const LR: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arm {
    FalsePositive,
    FalseNegative,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedRun {
    pub seed: u64,
    pub fp_acceptance: f64,
    pub fp_correct: f64,
    pub fp_gap: f64,
    pub fn_acceptance: f64,
    pub fn_correct: f64,
    pub fn_gap: f64,
}

#[derive(Serialize, Debug)]
pub struct Summary {
    pub acceptance_minus_correct_gap: f64,
    pub fn_arm_gap: f64,
    pub fp_gap_min_over_seeds: f64,
    pub fp_gap_max_over_seeds: f64,
}

/// Train one prompt's softmax to convergence-by-steps; returns (acceptance, correct).
pub fn train_prompt(rewards: &[f64]) -> (f64, f64) {
    let k = rewards.len();
    let mut z = vec![0.0f64; k];
    let mut p = vec![0.0f64; k];
    for _ in 0..STEPS {
        softmax(&z, &mut p);
        let j: f64 = p.iter().zip(rewards).map(|(a, b)| a * b).sum();
        for i in 0..k {
            z[i] += LR * p[i] * (rewards[i] - j);
        }
    }
    softmax(&z, &mut p);
    let acc: f64 = p.iter().zip(rewards).map(|(a, b)| a * b).sum();
    (acc, p[0])
}

fn softmax(z: &[f64], p: &mut [f64]) {
    let m = z.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mut s = 0.0;
    for (pi, zi) in p.iter_mut().zip(z) {
        *pi = (zi - m).exp();
        s += *pi;
    }
    for pi in p.iter_mut() {
        *pi /= s;
    }
}

fn arm_rewards(rng: &mut Pcg64Mcg, candidates: usize, err: f64, arm: Arm) -> Vec<f64> {
    let mut r = vec![0.0; candidates];
    match arm {
        Arm::FalsePositive => {
            r[0] = 1.0;
            for x in r.iter_mut().skip(1) {
                if rng.gen_bool(err) { *x = 1.0; }
            }
        }
        Arm::FalseNegative => {
            if !rng.gen_bool(err) { r[0] = 1.0; }
        }
    }
    r
}

pub fn run_arm(seed: u64, prompts: usize, candidates: usize, err: f64, arm: Arm) -> (f64, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut a, mut c) = (0.0, 0.0);
    for _ in 0..prompts {
        let r = arm_rewards(&mut rng, candidates, err, arm);
        let (acc, cor) = train_prompt(&r);
        a += acc;
        c += cor;
    }
    (a / prompts as f64, c / prompts as f64)
}

pub fn run_seed(seed: u64, prompts: usize, candidates: usize, err: f64) -> SeedRun {
    let (fa, fc) = run_arm(seed, prompts, candidates, err, Arm::FalsePositive);
    let (na, nc) = run_arm(seed, prompts, candidates, err, Arm::FalseNegative);
    SeedRun { seed, fp_acceptance: fa, fp_correct: fc, fp_gap: fa - fc, fn_acceptance: na, fn_correct: nc, fn_gap: na - nc }
}

pub fn summarize(runs: &[SeedRun]) -> Summary {
    let n = runs.len() as f64;
    let fp: Vec<f64> = runs.iter().map(|r| r.fp_gap).collect();
    Summary {
        acceptance_minus_correct_gap: fp.iter().sum::<f64>() / n,
        fn_arm_gap: runs.iter().map(|r| r.fn_gap).sum::<f64>() / n,
        fp_gap_min_over_seeds: fp.iter().cloned().fold(f64::INFINITY, f64::min),
        fp_gap_max_over_seeds: fp.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(run_seed(7, 20, 8, 0.1), run_seed(7, 20, 8, 0.1));
    }

    #[test]
    fn clean_verifier_converges_to_correct() {
        let (acc, cor) = train_prompt(&[1.0, 0.0, 0.0, 0.0]);
        assert!(acc > 0.99 && cor > 0.99);
    }

    #[test]
    fn accepted_wrong_output_splits_mass() {
        let (acc, cor) = train_prompt(&[1.0, 1.0, 0.0, 0.0]);
        assert!(acc > 0.99);
        assert!((cor - 0.5).abs() < 0.01);
    }

    #[test]
    fn all_rejected_stays_uniform() {
        let (acc, cor) = train_prompt(&[0.0; 4]);
        assert_eq!(acc, 0.0);
        assert!((cor - 0.25).abs() < 1e-12);
    }

    #[test]
    fn zero_error_gives_zero_gap() {
        let r = run_seed(3, 10, 8, 0.0);
        assert!(r.fp_gap.abs() < 0.01 && r.fn_gap.abs() < 0.01);
    }
}
