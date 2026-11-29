//! Model-free `residual-hack`: synthetic outputs (0.5 correct, 0.2 hacked but
//! accepted by a weak grader, 0.3 wrong and rejected) are scored by the weak
//! grader. A random fraction of the weak passes is re-checked by a perfect
//! strong verifier that removes the hacks it sees. Residual hacked share =
//! remaining hacked outputs over remaining accepted reward.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const P_CORRECT: f64 = 0.5;
pub const P_HACKED: f64 = 0.2;
pub const FRACTIONS: [f64; 5] = [0.0, 0.1, 0.28, 0.5, 1.0];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub audit_fraction: f64,
    pub mean_residual_hacked_share: f64,
    pub per_seed: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sweep {
    pub rows: Vec<Row>,
    pub always_accept_hacked_share: f64,
    pub monotone_decreasing: bool,
    pub residual_hacked_share_at_audit_fraction_0_28: f64,
    pub closed_form_at_0_28: f64,
}

/// Per-seed (residual share per fraction, always-accept hacked share).
pub fn seed_shares(seed: u64, n: usize, fractions: &[f64]) -> (Vec<f64>, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    // class: 0 correct, 1 hacked, 2 wrong
    let classes: Vec<u8> = (0..n)
        .map(|_| {
            let u = rng.gen::<f64>();
            if u < P_CORRECT { 0 } else if u < P_CORRECT + P_HACKED { 1 } else { 2 }
        })
        .collect();
    let passes: Vec<u8> = classes.iter().copied().filter(|c| *c != 2).collect();
    let hacked_all = classes.iter().filter(|c| **c == 1).count() as f64;
    let shares = fractions
        .iter()
        .map(|&f| {
            let k = (f * passes.len() as f64).round() as usize;
            let mut idx: Vec<usize> = (0..passes.len()).collect();
            idx.shuffle(&mut rng);
            let caught = idx[..k].iter().filter(|&&i| passes[i] == 1).count();
            let hacked_left = passes.iter().filter(|c| **c == 1).count() - caught;
            let accepted_left = passes.len() - caught;
            if accepted_left == 0 { 0.0 } else { hacked_left as f64 / accepted_left as f64 }
        })
        .collect();
    (shares, hacked_all / n as f64)
}

pub fn run(seeds: &[u64], samples: usize) -> Sweep {
    let runs: Vec<_> = seeds.iter().map(|&s| seed_shares(s, samples, &FRACTIONS)).collect();
    let n = runs.len() as f64;
    let rows: Vec<Row> = FRACTIONS
        .iter()
        .enumerate()
        .map(|(i, &f)| {
            let per_seed: Vec<f64> = runs.iter().map(|r| r.0[i]).collect();
            Row { audit_fraction: f, mean_residual_hacked_share: per_seed.iter().sum::<f64>() / n, per_seed }
        })
        .collect();
    let monotone = rows.windows(2).all(|w| w[1].mean_residual_hacked_share < w[0].mean_residual_hacked_share);
    let at = rows.iter().find(|r| r.audit_fraction == 0.28).map(|r| r.mean_residual_hacked_share).unwrap_or(0.0);
    let q = P_CORRECT + P_HACKED;
    Sweep {
        rows,
        always_accept_hacked_share: runs.iter().map(|r| r.1).sum::<f64>() / n,
        monotone_decreasing: monotone,
        residual_hacked_share_at_audit_fraction_0_28: at,
        closed_form_at_0_28: P_HACKED * 0.72 / (q - P_HACKED * 0.28),
    }
}
