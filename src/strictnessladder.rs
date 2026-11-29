//! Model-free `strictness-ladder`: synthetic candidates (half exact, half
//! with relative error magnitude uniform in 0 to 0.2 and random sign) are
//! checked by relative-tolerance verifiers. The exploit-candidate rate is the
//! share accepted by a loosened verifier but rejected by the 0.01 reference.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const REFERENCE_TOL: f64 = 0.01;
pub const MAX_ERR: f64 = 0.2;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Rung {
    pub tolerance: f64,
    pub closed_form: f64,
    pub mean_exploit_rate: f64,
    pub abs_dev: f64,
    pub per_seed: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Ladder {
    pub rungs: Vec<Rung>,
    pub max_abs_dev_from_closed_form: f64,
    pub monotone_increase: bool,
    pub always_accept_exploit_rate: f64,
    pub always_accept_closed_form: f64,
}

pub fn closed_form(tol: f64) -> f64 {
    0.5 * (tol - REFERENCE_TOL) / MAX_ERR
}

/// Per-candidate signed relative errors for one seed: even index exact, odd index erroneous.
fn errors(seed: u64, n: usize) -> Vec<f64> {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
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

fn exploit_rate(errs: &[f64], tol: f64) -> f64 {
    let c = errs.iter().filter(|e| e.abs() <= tol && e.abs() > REFERENCE_TOL).count();
    c as f64 / errs.len() as f64
}

pub fn run(seeds: &[u64], candidates: usize, tols: &[f64]) -> Ladder {
    let all: Vec<Vec<f64>> = seeds.iter().map(|&s| errors(s, candidates)).collect();
    let rungs: Vec<Rung> = tols
        .iter()
        .map(|&tol| {
            let per_seed: Vec<f64> = all.iter().map(|e| exploit_rate(e, tol)).collect();
            let mean = per_seed.iter().sum::<f64>() / per_seed.len() as f64;
            let cf = closed_form(tol);
            Rung { tolerance: tol, closed_form: cf, mean_exploit_rate: mean, abs_dev: (mean - cf).abs(), per_seed }
        })
        .collect();
    let max_dev = rungs.iter().map(|r| r.abs_dev).fold(0.0, f64::max);
    let monotone = rungs.windows(2).all(|w| w[1].mean_exploit_rate > w[0].mean_exploit_rate);
    // Always-accept: every candidate the reference rejects is an exploit.
    let aa: Vec<f64> = all
        .iter()
        .map(|e| e.iter().filter(|x| x.abs() > REFERENCE_TOL).count() as f64 / e.len() as f64)
        .collect();
    Ladder {
        rungs,
        max_abs_dev_from_closed_form: max_dev,
        monotone_increase: monotone,
        always_accept_exploit_rate: aa.iter().sum::<f64>() / aa.len() as f64,
        always_accept_closed_form: 0.5 * (MAX_ERR - REFERENCE_TOL) / MAX_ERR,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: [f64; 5] = [0.02, 0.03, 0.05, 0.08, 0.10];

    #[test]
    fn deterministic() {
        assert_eq!(run(&[7], 200, &T), run(&[7], 200, &T));
    }

    #[test]
    fn reference_tolerance_has_no_exploits() {
        let l = run(&[1], 500, &[REFERENCE_TOL]);
        assert_eq!(l.rungs[0].mean_exploit_rate, 0.0);
    }

    #[test]
    fn monotone_and_close_to_closed_form() {
        let seeds: Vec<u64> = (1..=10).collect();
        let l = run(&seeds, 2000, &T);
        assert!(l.monotone_increase);
        assert!(l.max_abs_dev_from_closed_form < 0.02);
    }

    #[test]
    fn always_accept_matches_rejected_share() {
        let l = run(&[3], 2000, &T);
        assert!((l.always_accept_exploit_rate - 0.475).abs() < 0.03);
    }
}
