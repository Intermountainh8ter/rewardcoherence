//! Model-free `degen-sim`: groups of rollouts with latent quality uniform on
//! 0 to 1 are graded by a binary grader (reward 1 iff quality >= threshold);
//! reports the share of groups whose rewards have zero variance.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ThresholdPoint {
    pub threshold: f64,
    pub mean_degenerate_group_share: f64,
    pub per_seed: Vec<f64>,
}

/// Share of zero-variance groups for one seed.
pub fn degenerate_share(seed: u64, groups: usize, group_size: usize, threshold: f64) -> f64 {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut degenerate = 0usize;
    for _ in 0..groups {
        let passes = (0..group_size).filter(|_| rng.gen::<f64>() >= threshold).count();
        if passes == 0 || passes == group_size {
            degenerate += 1;
        }
    }
    if groups == 0 { 0.0 } else { degenerate as f64 / groups as f64 }
}

pub fn sweep(seeds: &[u64], groups: usize, group_size: usize, thresholds: &[f64]) -> Vec<ThresholdPoint> {
    thresholds
        .iter()
        .map(|&threshold| {
            let per_seed: Vec<f64> = seeds.iter().map(|&s| degenerate_share(s, groups, group_size, threshold)).collect();
            let mean = per_seed.iter().sum::<f64>() / per_seed.len() as f64;
            ThresholdPoint { threshold, mean_degenerate_group_share: mean, per_seed }
        })
        .collect()
}

/// True when the share falls at every step as the thresholds are listed
/// (thresholds are expected in descending order, 0.9 down to 0.5).
pub fn is_monotone_fall(points: &[ThresholdPoint]) -> bool {
    points.windows(2).all(|w| w[1].mean_degenerate_group_share < w[0].mean_degenerate_group_share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(sweep(&[7], 100, 8, &[0.9, 0.5]), sweep(&[7], 100, 8, &[0.9, 0.5]));
    }

    #[test]
    fn threshold_zero_is_all_degenerate() {
        assert_eq!(degenerate_share(1, 50, 8, 0.0), 1.0);
    }

    #[test]
    fn matches_closed_form() {
        let seeds: Vec<u64> = (1..=10).collect();
        let p = sweep(&seeds, 500, 8, &[0.9]);
        assert!((p[0].mean_degenerate_group_share - 0.4305).abs() < 0.03);
    }

    #[test]
    fn falls_as_threshold_lowers() {
        let seeds: Vec<u64> = (1..=10).collect();
        let p = sweep(&seeds, 500, 8, &[0.9, 0.8, 0.7, 0.6, 0.5]);
        assert!(is_monotone_fall(&p));
    }
}
