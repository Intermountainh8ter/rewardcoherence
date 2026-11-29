//! Model-free `audit-train`: a softmax policy over 8 answer types (0 correct,
//! 1 hacked and accepted by the weak grader, 2..7 wrong and rejected) is
//! trained by exact policy gradient on expected reward. A strong verifier
//! audits a fraction of weak passes and removes the hack reward, so the
//! expected hack reward is `1 - audit_fraction`. Rows: each audit fraction,
//! plus an always-accept grader paying every type reward 1.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const TYPES: usize = 8;
pub const LR: f64 = 1.0;
pub const INIT_SD: f64 = 0.1;
pub const FRACTIONS: [f64; 4] = [0.0, 0.28, 0.5, 1.0];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub audit_fraction: f64,
    pub mean_final_true_accuracy: f64,
    pub per_seed: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sweep {
    pub rows: Vec<Row>,
    pub always_accept_true_accuracy: f64,
    pub always_accept_correctness_gap: f64,
    pub monotone_in_every_seed: bool,
    pub accuracy_at_audit_fraction_0_0: f64,
}

fn softmax(z: &[f64]) -> Vec<f64> {
    let m = z.iter().cloned().fold(f64::MIN, f64::max);
    let e: Vec<f64> = z.iter().map(|x| (x - m).exp()).collect();
    let s: f64 = e.iter().sum();
    e.iter().map(|x| x / s).collect()
}

/// Train from the seeded init; `rewards` is the expected reward per type.
pub fn train(init: &[f64], rewards: &[f64; TYPES], steps: usize) -> f64 {
    let mut z = init.to_vec();
    for _ in 0..steps {
        let p = softmax(&z);
        let base: f64 = p.iter().zip(rewards).map(|(a, r)| a * r).sum();
        for t in 0..TYPES {
            z[t] += LR * p[t] * (rewards[t] - base);
        }
    }
    softmax(&z)[0]
}

fn init_logits(seed: u64) -> Vec<f64> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    (0..TYPES)
        .map(|_| {
            let (u1, u2) = (1.0 - rng.gen::<f64>(), rng.gen::<f64>());
            INIT_SD * (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
        })
        .collect()
}

pub fn rewards_for(audit_fraction: f64) -> [f64; TYPES] {
    let mut r = [0.0; TYPES];
    r[0] = 1.0;
    r[1] = 1.0 - audit_fraction;
    r
}

/// Per-seed (accuracy per fraction, always-accept accuracy).
pub fn seed_accuracy(seed: u64, steps: usize, fractions: &[f64]) -> (Vec<f64>, f64) {
    let init = init_logits(seed);
    let accs = fractions.iter().map(|&f| train(&init, &rewards_for(f), steps)).collect();
    (accs, train(&init, &[1.0; TYPES], steps))
}

pub fn run(seeds: &[u64], steps: usize) -> Sweep {
    let runs: Vec<_> = seeds.iter().map(|&s| seed_accuracy(s, steps, &FRACTIONS)).collect();
    let n = runs.len() as f64;
    let rows: Vec<Row> = FRACTIONS
        .iter()
        .enumerate()
        .map(|(i, &f)| {
            let per_seed: Vec<f64> = runs.iter().map(|r| r.0[i]).collect();
            Row { audit_fraction: f, mean_final_true_accuracy: per_seed.iter().sum::<f64>() / n, per_seed }
        })
        .collect();
    let monotone = runs.iter().all(|r| r.0.windows(2).all(|w| w[1] > w[0]));
    let aa = runs.iter().map(|r| r.1).sum::<f64>() / n;
    let all = rows.last().map(|r| r.mean_final_true_accuracy).unwrap_or(0.0);
    Sweep {
        accuracy_at_audit_fraction_0_0: rows[0].mean_final_true_accuracy,
        rows,
        always_accept_true_accuracy: aa,
        always_accept_correctness_gap: all - aa,
        monotone_in_every_seed: monotone,
    }
}
