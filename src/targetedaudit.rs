//! Model-free `targeted-audit`: synthetic outputs (0.5 correct, 0.2 hacked but
//! accepted by a weak grader, 0.3 wrong and rejected). A budgeted share of the
//! weak passes is re-checked by a perfect strong verifier that removes the
//! hacks it sees. Random audit picks passes uniformly; targeted audit picks
//! the highest scores of a noisy Gaussian targeting score (hacked mean
//! `SEPARATION`, correct mean 0, unit sd).

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const P_CORRECT: f64 = 0.5;
pub const P_HACKED: f64 = 0.2;
pub const SEPARATION: f64 = 1.5;
pub const MARGIN: f64 = 0.05;
pub const BUDGETS: [f64; 20] = [
    0.05, 0.10, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.55, 0.60, 0.65, 0.70, 0.75, 0.80, 0.85, 0.90, 0.95, 1.0,
];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub budget: f64,
    pub targeted_residual: f64,
    pub random_residual: f64,
    pub random_closed_form: f64,
    pub gap: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sweep {
    pub rows: Vec<Row>,
    pub audit_nothing_residual: f64,
    pub targeted_beats_random_budget: Option<f64>,
    pub max_random_closed_form_deviation: f64,
}

fn gauss(rng: &mut Pcg64Mcg) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Per-seed (targeted residual, random residual) per budget, plus audit-nothing residual.
pub fn seed_shares(seed: u64, n: usize, budgets: &[f64]) -> (Vec<f64>, Vec<f64>, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    // (is_hacked, score) for weak passes only
    let mut passes: Vec<(bool, f64)> = Vec::new();
    for _ in 0..n {
        let u = rng.gen::<f64>();
        if u < P_CORRECT {
            passes.push((false, gauss(&mut rng)));
        } else if u < P_CORRECT + P_HACKED {
            passes.push((true, SEPARATION + gauss(&mut rng)));
        }
    }
    let m = passes.len();
    let total_hacked = passes.iter().filter(|p| p.0).count();
    let resid = |caught: usize| -> f64 {
        let left = m - caught;
        if left == 0 { 0.0 } else { (total_hacked - caught) as f64 / left as f64 }
    };
    let mut by_score: Vec<usize> = (0..m).collect();
    by_score.sort_by(|&a, &b| passes[b].1.partial_cmp(&passes[a].1).unwrap_or(std::cmp::Ordering::Equal));
    let mut shuffled: Vec<usize> = (0..m).collect();
    shuffled.shuffle(&mut rng);
    let (mut t, mut r) = (Vec::new(), Vec::new());
    for &b in budgets {
        let k = ((b * m as f64).round() as usize).min(m);
        let ct = by_score[..k].iter().filter(|&&i| passes[i].0).count();
        let cr = shuffled[..k].iter().filter(|&&i| passes[i].0).count();
        t.push(resid(ct));
        r.push(resid(cr));
    }
    (t, r, resid(0))
}

pub fn closed_form_random(b: f64) -> f64 {
    P_HACKED * (1.0 - b) / (P_CORRECT + P_HACKED - P_HACKED * b)
}

pub fn run(seeds: &[u64], samples: usize) -> Sweep {
    let runs: Vec<_> = seeds.iter().map(|&s| seed_shares(s, samples, &BUDGETS)).collect();
    let n = runs.len() as f64;
    let rows: Vec<Row> = BUDGETS
        .iter()
        .enumerate()
        .map(|(i, &b)| {
            let t = runs.iter().map(|r| r.0[i]).sum::<f64>() / n;
            let r = runs.iter().map(|r| r.1[i]).sum::<f64>() / n;
            Row { budget: b, targeted_residual: t, random_residual: r, random_closed_form: closed_form_random(b), gap: r - t }
        })
        .collect();
    let first = rows.iter().find(|r| r.gap >= MARGIN).map(|r| r.budget);
    let dev = rows.iter().map(|r| (r.random_residual - r.random_closed_form).abs()).fold(0.0, f64::max);
    Sweep {
        rows,
        audit_nothing_residual: runs.iter().map(|r| r.2).sum::<f64>() / n,
        targeted_beats_random_budget: first,
        max_random_closed_form_deviation: dev,
    }
}
