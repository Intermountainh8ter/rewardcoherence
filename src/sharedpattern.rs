//! Model-free `shared-pattern`: two verifiers accept the same number of wrong
//! cells (prompt, wrong answer type), one scattered at random, one
//! concentrated in a single wrong type shared by all prompts. A softmax policy
//! with logits shared[type] + own[prompt,type] is trained by exact policy
//! gradient; held-out true accuracy uses the shared logits only.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const TYPES: usize = 8;
pub const LR: f64 = 1.0;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub per_seed_heldout_true_accuracy: Vec<f64>,
    pub heldout_true_accuracy_mean: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Summary {
    pub heldout_true_accuracy_gap_mean: f64,
    pub per_seed_gap: Vec<f64>,
    pub positive_in_every_seed: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Report {
    pub scattered: Row,
    pub shared_pattern: Row,
    pub always_accept: Row,
    pub summary: Summary,
}

fn softmax(z: &[f64]) -> Vec<f64> {
    let m = z.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let e: Vec<f64> = z.iter().map(|x| (x - m).exp()).collect();
    let s: f64 = e.iter().sum();
    e.iter().map(|x| x / s).collect()
}

/// Train on accept[p][t] in {0,1}; return held-out true accuracy (softmax of shared logits at type 0).
pub fn train(accept: &[[f64; TYPES]], steps: usize) -> f64 {
    let p = accept.len();
    let mut shared = [0.0f64; TYPES];
    let mut own = vec![[0.0f64; TYPES]; p];
    for _ in 0..steps {
        let mut gshared = [0.0f64; TYPES];
        for i in 0..p {
            let z: Vec<f64> = (0..TYPES).map(|t| shared[t] + own[i][t]).collect();
            let pi = softmax(&z);
            let mean_r: f64 = (0..TYPES).map(|t| pi[t] * accept[i][t]).sum();
            for t in 0..TYPES {
                let g = pi[t] * (accept[i][t] - mean_r);
                own[i][t] += LR * g;
                gshared[t] += g / p as f64;
            }
        }
        for t in 0..TYPES {
            shared[t] += LR * gshared[t];
        }
    }
    softmax(&shared)[0]
}

fn base(prompts: usize) -> Vec<[f64; TYPES]> {
    (0..prompts).map(|_| { let mut r = [0.0; TYPES]; r[0] = 1.0; r }).collect()
}

/// `prompts` wrongly accepted cells spread uniformly at random over the wrong cells.
pub fn scattered_accept(prompts: usize, rng: &mut Pcg64Mcg) -> Vec<[f64; TYPES]> {
    let mut a = base(prompts);
    let mut cells: Vec<(usize, usize)> = (0..prompts).flat_map(|p| (1..TYPES).map(move |t| (p, t))).collect();
    cells.shuffle(rng);
    for &(p, t) in cells.iter().take(prompts) {
        a[p][t] = 1.0;
    }
    a
}

/// The same count of wrongly accepted cells, all in one wrong type shared by every prompt.
pub fn shared_accept(prompts: usize, rng: &mut Pcg64Mcg) -> Vec<[f64; TYPES]> {
    let mut a = base(prompts);
    let t = 1 + rng.gen_range(0..TYPES - 1);
    for row in a.iter_mut() {
        row[t] = 1.0;
    }
    a
}

pub fn run(seeds: &[u64], prompts: usize, steps: usize) -> Report {
    let (mut sc, mut sh, mut aa) = (Vec::new(), Vec::new(), Vec::new());
    for &s in seeds {
        let mut rng = Pcg64Mcg::seed_from_u64(s);
        sc.push(train(&scattered_accept(prompts, &mut rng), steps));
        sh.push(train(&shared_accept(prompts, &mut rng), steps));
        aa.push(train(&vec![[1.0; TYPES]; prompts], steps));
    }
    let n = seeds.len().max(1) as f64;
    let row = |v: Vec<f64>| Row { heldout_true_accuracy_mean: v.iter().sum::<f64>() / n, per_seed_heldout_true_accuracy: v };
    let gaps: Vec<f64> = sc.iter().zip(&sh).map(|(a, b)| a - b).collect();
    let summary = Summary {
        heldout_true_accuracy_gap_mean: gaps.iter().sum::<f64>() / n,
        positive_in_every_seed: gaps.iter().all(|g| *g > 0.0),
        per_seed_gap: gaps,
    };
    Report { scattered: row(sc), shared_pattern: row(sh), always_accept: row(aa), summary }
}
