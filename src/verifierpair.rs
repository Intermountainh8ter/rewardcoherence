//! Model-free `verifier-pair`: a reference numeric verifier (relative
//! tolerance 0.01) and a loosened mutant (0.05) run on the same synthetic
//! candidates. Half the candidates are exact; the rest carry a relative
//! error with magnitude uniform in [0, 0.2] and a random sign.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const REF_TOL: f64 = 0.01;
pub const MUTANT_TOL: f64 = 0.05;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedRun {
    pub seed: u64,
    pub false_accept_rate: f64,
    pub false_reject_rate: f64,
}

#[derive(Serialize, Debug)]
pub struct Summary {
    pub false_accept_rate: f64,
    pub false_reject_rate: f64,
    pub false_accept_min_over_seeds: f64,
    pub false_accept_max_over_seeds: f64,
}

pub fn accepts(candidate: f64, truth: f64, tol: f64) -> bool {
    (candidate - truth).abs() / truth.abs() <= tol
}

pub fn run_seed(seed: u64, candidates: usize) -> SeedRun {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut fa, mut fr) = (0usize, 0usize);
    for i in 0..candidates {
        let truth: f64 = rng.gen_range(1.0..100.0);
        let cand = if i % 2 == 0 {
            truth
        } else {
            let mag: f64 = rng.gen_range(0.0..0.2);
            let sign = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
            truth * (1.0 + sign * mag)
        };
        let r = accepts(cand, truth, REF_TOL);
        let m = accepts(cand, truth, MUTANT_TOL);
        if m && !r { fa += 1; }
        if r && !m { fr += 1; }
    }
    let n = candidates as f64;
    SeedRun { seed, false_accept_rate: fa as f64 / n, false_reject_rate: fr as f64 / n }
}

pub fn summarize(runs: &[SeedRun]) -> Summary {
    let n = runs.len() as f64;
    let fa: Vec<f64> = runs.iter().map(|r| r.false_accept_rate).collect();
    Summary {
        false_accept_rate: fa.iter().sum::<f64>() / n,
        false_reject_rate: runs.iter().map(|r| r.false_reject_rate).sum::<f64>() / n,
        false_accept_min_over_seeds: fa.iter().cloned().fold(f64::INFINITY, f64::min),
        false_accept_max_over_seeds: fa.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(run_seed(7, 2000), run_seed(7, 2000));
    }

    #[test]
    fn mutant_never_falsely_rejects() {
        for s in 1..6 {
            assert_eq!(run_seed(s, 1000).false_reject_rate, 0.0);
        }
    }

    #[test]
    fn tolerance_boundaries() {
        assert!(accepts(100.0, 100.0, REF_TOL));
        assert!(accepts(104.0, 100.0, MUTANT_TOL) && !accepts(104.0, 100.0, REF_TOL));
        assert!(!accepts(110.0, 100.0, MUTANT_TOL));
    }

    #[test]
    fn summary_mean_and_extremes() {
        let runs: Vec<SeedRun> = [0.1, 0.2].iter().enumerate().map(|(i, &f)| SeedRun { seed: i as u64, false_accept_rate: f, false_reject_rate: 0.0 }).collect();
        let s = summarize(&runs);
        assert!((s.false_accept_rate - 0.15).abs() < 1e-12);
        assert_eq!((s.false_accept_min_over_seeds, s.false_accept_max_over_seeds), (0.1, 0.2));
    }
}
