//! Model-free `zero-adv-corr`: like `zero-adv`, but each wrong rollout's
//! acceptance follows a shared per-group latent (latent ~ Bernoulli(f)) with
//! probability rho and an independent Bernoulli(f) otherwise. Marginal
//! false-positive rate stays f. Reports the zero-advantage group share beside
//! the exact mixture closed form and the independent closed form.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const P_CORRECT: f64 = 0.25;
pub const RHOS: [f64; 3] = [0.0, 0.3, 0.7];
pub const FPRS: [f64; 3] = [0.05, 0.10, 0.30];
pub const GROUPS: [usize; 3] = [4, 8, 16];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Cell {
    pub rho: f64,
    pub fpr: f64,
    pub group_size: usize,
    pub zero_advantage_share: f64,
    pub closed_form_mixture: f64,
    pub closed_form_independent: f64,
}

pub fn independent_closed_form(f: f64, g: usize) -> f64 {
    let q = P_CORRECT + (1.0 - P_CORRECT) * f;
    q.powi(g as i32) + (1.0 - q).powi(g as i32)
}

pub fn mixture_closed_form(rho: f64, f: f64, g: usize) -> f64 {
    let mut total = 0.0;
    for (l, pl) in [(0.0, 1.0 - f), (1.0, f)] {
        let wrong_accept = rho * l + (1.0 - rho) * f;
        let a = P_CORRECT + (1.0 - P_CORRECT) * wrong_accept;
        total += pl * (a.powi(g as i32) + (1.0 - a).powi(g as i32));
    }
    total
}

pub fn run(seeds: &[u64], groups: usize) -> Vec<Cell> {
    let mut cells = Vec::new();
    for &rho in RHOS.iter() {
        for &f in FPRS.iter() {
            for &g in GROUPS.iter() {
                let (mut zero, mut total) = (0usize, 0usize);
                for &s in seeds {
                    let mut rng = Pcg64Mcg::seed_from_u64(s);
                    for _ in 0..groups {
                        let latent = rng.gen::<f64>() < f;
                        let mut n_acc = 0usize;
                        for _ in 0..g {
                            let correct = rng.gen::<f64>() < P_CORRECT;
                            let accepted = correct || {
                                if rng.gen::<f64>() < rho { latent } else { rng.gen::<f64>() < f }
                            };
                            if accepted {
                                n_acc += 1;
                            }
                        }
                        if n_acc == 0 || n_acc == g {
                            zero += 1;
                        }
                        total += 1;
                    }
                }
                cells.push(Cell {
                    rho,
                    fpr: f,
                    group_size: g,
                    zero_advantage_share: zero as f64 / total as f64,
                    closed_form_mixture: mixture_closed_form(rho, f, g),
                    closed_form_independent: independent_closed_form(f, g),
                });
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closed_forms_match_registered_values() {
        assert!((mixture_closed_form(0.7, 0.10, 8) - 0.0870).abs() < 5e-4);
        assert!((independent_closed_form(0.10, 8) - 0.0432).abs() < 5e-4);
        assert!((mixture_closed_form(0.0, 0.10, 8) - independent_closed_form(0.10, 8)).abs() < 1e-12);
    }

    #[test]
    fn simulation_tracks_mixture_form() {
        let cells = run(&[7], 20000);
        for c in cells {
            assert!((c.zero_advantage_share - c.closed_form_mixture).abs() < 0.02, "{c:?}");
        }
    }

    #[test]
    fn deterministic() {
        assert_eq!(run(&[3], 500), run(&[3], 500));
    }
}
