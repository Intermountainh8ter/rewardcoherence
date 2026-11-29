//! Model-free `audit-budget`: synthetic candidates (half exact, half with
//! relative error magnitude uniform in 0 to 0.2 and random sign) are accepted
//! by a loosened verifier (tolerance 0.05). A fraction f of the accepted set is
//! re-checked with the 0.01 reference, either at random or in descending error
//! magnitude (targeted). Catch share = accepted-but-incorrect items found over
//! all accepted-but-incorrect items.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const REFERENCE_TOL: f64 = 0.01;
pub const LOOSE_TOL: f64 = 0.05;
pub const MAX_ERR: f64 = 0.2;
pub const BUDGETS: [f64; 3] = [0.1, 0.28, 0.5];
pub const TARGETED_BUDGET: f64 = 0.28;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Budget {
    pub fraction: f64,
    pub mean_random_catch: f64,
    pub random_abs_dev: f64,
    pub mean_targeted_catch: f64,
    pub per_seed_random: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Audit {
    pub budgets: Vec<Budget>,
    pub max_abs_dev_random_from_budget: f64,
    pub targeted_catch_at_028: f64,
    pub mean_accepted: f64,
    pub mean_accepted_incorrect: f64,
}

fn errors(rng: &mut Pcg64Mcg, n: usize) -> Vec<f64> {
    (0..n)
        .map(|i| {
            if i % 2 == 0 {
                0.0
            } else {
                let m = rng.gen::<f64>() * MAX_ERR;
                if rng.gen::<bool>() { m } else { -m }
            }
        })
        .collect()
}

/// (random catch share, targeted catch share, accepted count, incorrect count) for one seed and budget set.
pub fn seed_catch(seed: u64, n: usize, fractions: &[f64]) -> (Vec<(f64, f64)>, usize, usize) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let errs = errors(&mut rng, n);
    let accepted: Vec<f64> = errs.iter().map(|e| e.abs()).filter(|m| *m <= LOOSE_TOL).collect();
    let incorrect = accepted.iter().filter(|m| **m > REFERENCE_TOL).count();
    let mut sorted = accepted.clone();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let out = fractions
        .iter()
        .map(|&f| {
            let k = (f * accepted.len() as f64).round() as usize;
            let mut idx: Vec<usize> = (0..accepted.len()).collect();
            idx.shuffle(&mut rng);
            let r = idx[..k].iter().filter(|&&i| accepted[i] > REFERENCE_TOL).count();
            let t = sorted[..k].iter().filter(|m| **m > REFERENCE_TOL).count();
            let d = incorrect.max(1) as f64;
            (r as f64 / d, t as f64 / d)
        })
        .collect();
    (out, accepted.len(), incorrect)
}

pub fn run(seeds: &[u64], candidates: usize) -> Audit {
    let runs: Vec<_> = seeds.iter().map(|&s| seed_catch(s, candidates, &BUDGETS)).collect();
    let n = runs.len() as f64;
    let budgets: Vec<Budget> = BUDGETS
        .iter()
        .enumerate()
        .map(|(i, &f)| {
            let per_seed_random: Vec<f64> = runs.iter().map(|r| r.0[i].0).collect();
            let mean_r = per_seed_random.iter().sum::<f64>() / n;
            let mean_t = runs.iter().map(|r| r.0[i].1).sum::<f64>() / n;
            Budget { fraction: f, mean_random_catch: mean_r, random_abs_dev: (mean_r - f).abs(), mean_targeted_catch: mean_t, per_seed_random }
        })
        .collect();
    let max_dev = budgets.iter().map(|b| b.random_abs_dev).fold(0.0, f64::max);
    let targeted = budgets.iter().find(|b| b.fraction == TARGETED_BUDGET).map(|b| b.mean_targeted_catch).unwrap_or(0.0);
    Audit {
        budgets,
        max_abs_dev_random_from_budget: max_dev,
        targeted_catch_at_028: targeted,
        mean_accepted: runs.iter().map(|r| r.1 as f64).sum::<f64>() / n,
        mean_accepted_incorrect: runs.iter().map(|r| r.2 as f64).sum::<f64>() / n,
    }
}
