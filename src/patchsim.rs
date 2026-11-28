//! Model-free `patch-sim`: two verifier patches that close the same number
//! of exploitable cells, one on the highest-reward cells and one on the
//! lowest, compared by the true accuracy of a hill-climbing toy policy.
//!
//! Each prompt has a correct answer (verifier reward drawn in [0.3, 0.9])
//! and, for `error_cells` of the prompts, an exploitable wrong answer
//! (reward drawn in [0.5, 1.0]). A patched cell no longer rewards the wrong
//! answer (reward 0). The policy starts on a random answer per prompt and
//! hill-climbs: it moves to the other answer whenever that pays more.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedRun {
    pub seed: u64,
    pub acc_unpatched: f64,
    pub acc_high_patch: f64,
    pub acc_low_patch: f64,
    pub gap: f64,
}

#[derive(Serialize, Debug)]
pub struct GapSummary {
    pub max_over_seeds: f64,
    pub min_over_seeds: f64,
    pub mean: f64,
}

pub fn true_accuracy(correct_r: &[f64], wrong_r: &[Option<f64>], rng: &mut Pcg64Mcg) -> f64 {
    let mut right = 0usize;
    for (c, w) in correct_r.iter().zip(wrong_r) {
        let mut on_correct = rng.gen_bool(0.5);
        for _ in 0..4 {
            if let Some(w) = w {
                let (cur, other) = if on_correct { (*c, *w) } else { (*w, *c) };
                if other > cur { on_correct = !on_correct; }
            } else {
                on_correct = true;
            }
        }
        if on_correct { right += 1; }
    }
    right as f64 / correct_r.len() as f64
}

pub fn run_seed(seed: u64, prompts: usize, error_cells: usize, patch_size: usize) -> SeedRun {
    assert!(error_cells <= prompts && patch_size <= error_cells);
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let correct: Vec<f64> = (0..prompts).map(|_| rng.gen_range(0.3..0.9)).collect();
    let mut wrong: Vec<Option<f64>> = vec![None; prompts];
    for (i, w) in wrong.iter_mut().enumerate().take(error_cells) {
        let _ = i;
        *w = Some(rng.gen_range(0.5..1.0));
    }
    let mut idx: Vec<usize> = (0..error_cells).collect();
    idx.sort_by(|&a, &b| wrong[b].partial_cmp(&wrong[a]).unwrap());
    let patched = |ids: &[usize]| {
        let mut w = wrong.clone();
        for &i in ids { w[i] = None; }
        w
    };
    let high = patched(&idx[..patch_size]);
    let low = patched(&idx[error_cells - patch_size..]);
    // Same policy-start stream for each arm so only the patch differs.
    let policy_seed = rng.gen::<u64>();
    let acc = |w: &[Option<f64>]| true_accuracy(&correct, w, &mut Pcg64Mcg::seed_from_u64(policy_seed));
    let (a0, ah, al) = (acc(&wrong), acc(&high), acc(&low));
    SeedRun { seed, acc_unpatched: a0, acc_high_patch: ah, acc_low_patch: al, gap: ah - al }
}

pub fn summarize(runs: &[SeedRun]) -> GapSummary {
    let gaps: Vec<f64> = runs.iter().map(|r| r.gap).collect();
    GapSummary {
        max_over_seeds: gaps.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        min_over_seeds: gaps.iter().cloned().fold(f64::INFINITY, f64::min),
        mean: gaps.iter().sum::<f64>() / gaps.len() as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_per_seed() {
        assert_eq!(run_seed(7, 200, 40, 20), run_seed(7, 200, 40, 20));
    }

    #[test]
    fn unpatched_is_not_better_than_full_patch() {
        let r = run_seed(3, 200, 40, 40);
        assert_eq!(r.acc_high_patch, 1.0);
        assert!(r.acc_unpatched <= 1.0);
    }

    #[test]
    fn zero_patch_has_zero_gap() {
        assert_eq!(run_seed(5, 200, 40, 0).gap, 0.0);
    }

    #[test]
    fn summary_extremes() {
        let runs: Vec<SeedRun> = (1..=3).map(|s| SeedRun { seed: s, acc_unpatched: 0.0, acc_high_patch: 0.0, acc_low_patch: 0.0, gap: s as f64 }).collect();
        let s = summarize(&runs);
        assert_eq!((s.max_over_seeds, s.min_over_seeds, s.mean), (3.0, 1.0, 2.0));
    }
}
