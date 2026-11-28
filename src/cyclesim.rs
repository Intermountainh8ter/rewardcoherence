//! Model-free `cycle-sim`: items with a known transitive order, every pair
//! compared once with an independent flip probability p; reports the share of
//! item triplets that form a preference cycle.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct NoisePoint {
    pub noise: f64,
    pub mean_triplet_cycle_fraction: f64,
    pub per_seed: Vec<f64>,
}

/// Triplet cycle fraction for one seed. `win[i][j]` is true when i beats j.
pub fn cycle_fraction(seed: u64, items: usize, noise: f64) -> f64 {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let mut win = vec![vec![false; items]; items];
    for i in 0..items {
        for j in (i + 1)..items {
            // true order: lower index is better
            let flip = rng.gen::<f64>() < noise;
            let i_wins = !flip;
            win[i][j] = i_wins;
            win[j][i] = !i_wins;
        }
    }
    let (mut cycles, mut total) = (0u64, 0u64);
    for a in 0..items {
        for b in (a + 1)..items {
            for c in (b + 1)..items {
                total += 1;
                let cyc = (win[a][b] && win[b][c] && win[c][a]) || (win[b][a] && win[c][b] && win[a][c]);
                if cyc {
                    cycles += 1;
                }
            }
        }
    }
    if total == 0 { 0.0 } else { cycles as f64 / total as f64 }
}

pub fn sweep(seeds: &[u64], items: usize, noises: &[f64]) -> Vec<NoisePoint> {
    noises
        .iter()
        .map(|&noise| {
            let per_seed: Vec<f64> = seeds.iter().map(|&s| cycle_fraction(s, items, noise)).collect();
            let mean = per_seed.iter().sum::<f64>() / per_seed.len() as f64;
            NoisePoint { noise, mean_triplet_cycle_fraction: mean, per_seed }
        })
        .collect()
}

pub fn is_monotone(points: &[NoisePoint]) -> bool {
    points.windows(2).all(|w| w[1].mean_triplet_cycle_fraction > w[0].mean_triplet_cycle_fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        assert_eq!(sweep(&[7], 20, &[0.1, 0.3]), sweep(&[7], 20, &[0.1, 0.3]));
    }

    #[test]
    fn zero_noise_has_no_cycles() {
        assert_eq!(cycle_fraction(1, 30, 0.0), 0.0);
    }

    #[test]
    fn matches_closed_form() {
        let p = sweep(&[1, 2, 3, 4], 40, &[0.1]);
        assert!((p[0].mean_triplet_cycle_fraction - 0.09).abs() < 0.02);
    }

    #[test]
    fn rises_with_noise() {
        let p = sweep(&[3, 4], 30, &[0.0, 0.05, 0.1, 0.2, 0.3]);
        assert!(is_monotone(&p));
    }
}
