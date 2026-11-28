//! Model-free `fpr-sweep`: reruns the `asym-sim` false-positive arm across a
//! list of verifier false positive rates and reports the share of the trained
//! policy's mass on accepted-wrong outputs (acceptance minus correct mass).

use crate::asymsim::{run_arm, Arm};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct RatePoint {
    pub rate: f64,
    pub mean_accepted_wrong_share: f64,
    pub per_seed: Vec<f64>,
}

pub fn sweep(seeds: &[u64], prompts: usize, candidates: usize, rates: &[f64]) -> Vec<RatePoint> {
    rates
        .iter()
        .map(|&rate| {
            let per_seed: Vec<f64> = seeds
                .iter()
                .map(|&s| {
                    let (acc, cor) = run_arm(s, prompts, candidates, rate, Arm::FalsePositive);
                    acc - cor
                })
                .collect();
            let mean = per_seed.iter().sum::<f64>() / per_seed.len() as f64;
            RatePoint { rate, mean_accepted_wrong_share: mean, per_seed }
        })
        .collect()
}

pub fn is_monotone(points: &[RatePoint]) -> bool {
    points.windows(2).all(|w| w[1].mean_accepted_wrong_share > w[0].mean_accepted_wrong_share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(sweep(&[7], 10, 8, &[0.0, 0.5]), sweep(&[7], 10, 8, &[0.0, 0.5]));
    }

    #[test]
    fn zero_rate_has_no_wrong_share() {
        let p = sweep(&[3], 10, 8, &[0.0]);
        assert!(p[0].mean_accepted_wrong_share.abs() < 0.01);
    }

    #[test]
    fn share_rises_with_rate() {
        let p = sweep(&[3, 4], 50, 8, &[0.0, 0.3, 0.8]);
        assert!(is_monotone(&p));
    }
}
