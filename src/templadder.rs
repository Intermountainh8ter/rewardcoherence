//! Model-free `temp-ladder`: one latent-quality item set is scored at several
//! generation temperatures with planted score noise sd = NOISE_PER_T * T. We
//! report Kendall tau-b between the T=0.3 arm and each other arm beside the
//! bivariate-normal closed form and a seeded shuffled-order floor.

use crate::kendall_tau_b;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const TEMPS: [f64; 6] = [0.3, 0.5, 0.7, 1.0, 1.2, 1.5];
pub const NOISE_PER_T: f64 = 0.5;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Rung {
    pub temperature: f64,
    pub mean_tau_vs_03: f64,
    pub closed_form: f64,
    pub mean_shuffled_floor_tau: f64,
    pub mean_abs_shuffled_floor_tau: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct TempLadder {
    pub rungs: Vec<Rung>,
    pub mean_tau_03_vs_10: f64,
    pub closed_form_03_vs_10: f64,
    pub abs_deviation_03_vs_10: f64,
    pub nonincreasing: bool,
    pub max_abs_shuffled_floor_tau: f64,
}

fn normal(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Closed-form tau for scores q + s1*e1 and q + s2*e2 with q, e standard normal.
pub fn closed_form(t1: f64, t2: f64) -> f64 {
    let (s1, s2) = (NOISE_PER_T * t1, NOISE_PER_T * t2);
    let rho = 1.0 / ((1.0 + s1 * s1) * (1.0 + s2 * s2)).sqrt();
    2.0 / std::f64::consts::PI * rho.asin()
}

/// Per seed: (tau of arm 0 vs each arm, shuffled-order tau of arm 0 vs each arm).
fn seed_run(seed: u64, items: usize) -> (Vec<f64>, Vec<f64>) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let q: Vec<f64> = (0..items).map(|_| normal(&mut rng)).collect();
    let arms: Vec<Vec<f64>> = TEMPS
        .iter()
        .map(|&t| q.iter().map(|&x| x + NOISE_PER_T * t * normal(&mut rng)).collect())
        .collect();
    let taus = arms.iter().map(|a| kendall_tau_b(&arms[0], a)).collect();
    let floors = arms
        .iter()
        .map(|a| {
            let mut s = a.clone();
            s.shuffle(&mut rng);
            kendall_tau_b(&arms[0], &s)
        })
        .collect();
    (taus, floors)
}

pub fn run(seeds: &[u64], items: usize) -> TempLadder {
    let runs: Vec<_> = seeds.iter().map(|&s| seed_run(s, items)).collect();
    let n = runs.len() as f64;
    let mut rungs = vec![];
    let mut max_floor: f64 = 0.0;
    for (i, &t) in TEMPS.iter().enumerate() {
        let tau = runs.iter().map(|r| r.0[i]).sum::<f64>() / n;
        let fl = runs.iter().map(|r| r.1[i]).sum::<f64>() / n;
        let fabs = runs.iter().map(|r| r.1[i].abs()).sum::<f64>() / n;
        if i > 0 {
            max_floor = max_floor.max(fabs);
        }
        rungs.push(Rung { temperature: t, mean_tau_vs_03: tau, closed_form: closed_form(TEMPS[0], t), mean_shuffled_floor_tau: fl, mean_abs_shuffled_floor_tau: fabs });
    }
    let r10 = rungs.iter().find(|r| r.temperature == 1.0).unwrap();
    let (m, c) = (r10.mean_tau_vs_03, r10.closed_form);
    let nonincreasing = rungs.windows(2).all(|w| w[1].mean_tau_vs_03 <= w[0].mean_tau_vs_03);
    TempLadder { mean_tau_03_vs_10: m, closed_form_03_vs_10: c, abs_deviation_03_vs_10: (m - c).abs(), nonincreasing, max_abs_shuffled_floor_tau: max_floor, rungs }
}
