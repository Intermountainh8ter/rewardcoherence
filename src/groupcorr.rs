//! Model-free `group-corr`: groups of eight binary verifier-error indicators
//! (marginal error rate 0.3) drawn from a beta-binomial with intraclass
//! correlation rho (Polya urn, so no extra dependency). Reports the
//! design-effect effective sample size 8 / (1 + 7 * rho_hat) and the share of
//! groups whose eight verdicts are all equal (zero group-relative advantage).

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const GROUP: usize = 8;
pub const P_ERR: f64 = 0.3;
pub const RHOS: [f64; 8] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.530, 0.6];
pub const TARGET_RHO: f64 = 0.530;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub rho: f64,
    pub mean_effective_n: f64,
    pub closed_form_effective_n: f64,
    pub mean_all_equal_share: f64,
    pub per_seed_effective_n: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sweep {
    pub rows: Vec<Row>,
    pub effective_n_at_rho_0_530: f64,
    pub closed_form_at_rho_0_530: f64,
    pub all_equal_share_increase_over_rho_0: f64,
}

pub fn closed_form_effective_n(rho: f64) -> f64 {
    GROUP as f64 / (1.0 + (GROUP as f64 - 1.0) * rho)
}

/// Draw `n` group error counts; rho = 0 is iid Bernoulli.
pub fn draw_counts(rng: &mut Pcg64Mcg, rho: f64, n: usize) -> Vec<u8> {
    let conc = if rho > 0.0 { (1.0 - rho) / rho } else { f64::INFINITY };
    (0..n)
        .map(|_| {
            let mut k = 0u8;
            for i in 0..GROUP {
                let p = if conc.is_finite() {
                    (P_ERR * conc + k as f64) / (conc + i as f64)
                } else {
                    P_ERR
                };
                if rng.gen::<f64>() < p {
                    k += 1;
                }
            }
            k
        })
        .collect()
}

/// (effective n from the estimated rho, all-equal share). rho_hat comes from
/// the variance of the group sums: Var(sum) = m p (1-p) (1 + (m-1) rho).
pub fn stats(counts: &[u8]) -> (f64, f64) {
    let n = counts.len() as f64;
    let m = GROUP as f64;
    let mean = counts.iter().map(|&k| k as f64).sum::<f64>() / n;
    let var = counts.iter().map(|&k| (k as f64 - mean).powi(2)).sum::<f64>() / (n - 1.0);
    let p = mean / m;
    let rho_hat = (var / (m * p * (1.0 - p)) - 1.0) / (m - 1.0);
    let eff = m / (1.0 + (m - 1.0) * rho_hat);
    let all_equal = counts.iter().filter(|&&k| k == 0 || k as usize == GROUP).count() as f64 / n;
    (eff, all_equal)
}

pub fn run(seeds: &[u64], groups: usize) -> Sweep {
    let ns = seeds.len() as f64;
    let rows: Vec<Row> = RHOS
        .iter()
        .map(|&rho| {
            let per: Vec<(f64, f64)> = seeds
                .iter()
                .map(|&s| {
                    let mut rng = Pcg64Mcg::seed_from_u64(s);
                    stats(&draw_counts(&mut rng, rho, groups))
                })
                .collect();
            Row {
                rho,
                mean_effective_n: per.iter().map(|x| x.0).sum::<f64>() / ns,
                closed_form_effective_n: closed_form_effective_n(rho),
                mean_all_equal_share: per.iter().map(|x| x.1).sum::<f64>() / ns,
                per_seed_effective_n: per.iter().map(|x| x.0).collect(),
            }
        })
        .collect();
    let at = rows.iter().find(|r| r.rho == TARGET_RHO).unwrap();
    let base = rows.iter().find(|r| r.rho == 0.0).unwrap();
    Sweep {
        effective_n_at_rho_0_530: at.mean_effective_n,
        closed_form_at_rho_0_530: at.closed_form_effective_n,
        all_equal_share_increase_over_rho_0: at.mean_all_equal_share - base.mean_all_equal_share,
        rows,
    }
}
