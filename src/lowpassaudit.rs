//! Model-free `lowpass-audit`: synthetic groups of rollouts, a fraction of
//! which are hack-prone (low weak-verifier pass probability). A label budget
//! audits groups either at random or fewest-weak-passes first (ties broken at
//! random). Catch share = hack-prone groups audited over all hack-prone groups.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const ROLLOUTS: usize = 8;
pub const HACK_FRACTION: f64 = 0.2;
pub const P_HACK: f64 = 0.2;
pub const P_OTHER: f64 = 0.6;
pub const BUDGET: f64 = 0.2;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Summary {
    pub budget: f64,
    pub mean_low_pass_first_catch_share: f64,
    pub mean_random_catch_share: f64,
    pub low_pass_first_minus_random_catch_share: f64,
    pub random_abs_dev_from_budget: f64,
    pub per_seed_low_pass_first: Vec<f64>,
    pub per_seed_random: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Audit {
    pub summary: Summary,
}

/// (low-pass-first share, random share) for one seed.
pub fn seed_catch(seed: u64, groups: usize) -> (f64, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut hack = Vec::with_capacity(groups);
    let mut passes = Vec::with_capacity(groups);
    for _ in 0..groups {
        let h = rng.gen::<f64>() < HACK_FRACTION;
        let p = if h { P_HACK } else { P_OTHER };
        passes.push((0..ROLLOUTS).filter(|_| rng.gen::<f64>() < p).count());
        hack.push(h);
    }
    let total = hack.iter().filter(|h| **h).count().max(1) as f64;
    let k = (BUDGET * groups as f64).round() as usize;
    let mut idx: Vec<usize> = (0..groups).collect();
    idx.shuffle(&mut rng);
    let rand_caught = idx[..k].iter().filter(|&&i| hack[i]).count() as f64;
    idx.shuffle(&mut rng);
    idx.sort_by_key(|&i| passes[i]); // stable: ties keep the shuffled (random) order
    let low_caught = idx[..k].iter().filter(|&&i| hack[i]).count() as f64;
    (low_caught / total, rand_caught / total)
}

pub fn run(seeds: &[u64], groups: usize) -> Audit {
    let runs: Vec<(f64, f64)> = seeds.iter().map(|&s| seed_catch(s, groups)).collect();
    let n = runs.len().max(1) as f64;
    let low: Vec<f64> = runs.iter().map(|r| r.0).collect();
    let rnd: Vec<f64> = runs.iter().map(|r| r.1).collect();
    let ml = low.iter().sum::<f64>() / n;
    let mr = rnd.iter().sum::<f64>() / n;
    Audit {
        summary: Summary {
            budget: BUDGET,
            mean_low_pass_first_catch_share: ml,
            mean_random_catch_share: mr,
            low_pass_first_minus_random_catch_share: ml - mr,
            random_abs_dev_from_budget: (mr - BUDGET).abs(),
            per_seed_low_pass_first: low,
            per_seed_random: rnd,
        },
    }
}
