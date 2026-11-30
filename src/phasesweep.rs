//! Model-free `phase-sweep`: a softmax policy over one correct and seven wrong
//! answer types is trained by exact policy gradient against a verifier that
//! accepts the correct type and each wrong type with probability f (the accept
//! mask is drawn once per trial). Reports the share of trials whose final true
//! accuracy falls below half the initial true accuracy. Always-accept and
//! coin-flip responder rows use the same trials.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const TYPES: usize = 8;
pub const STEPS: usize = 300;
pub const LR: f64 = 1.0;
pub const PRIOR_SD: f64 = 0.5;
pub const FPRS: [f64; 5] = [0.0, 0.1, 0.2, 0.3, 0.5];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    pub collapse_fraction: f64,
    pub mean_final_accuracy: f64,
    pub mean_initial_accuracy: f64,
}

fn softmax(l: &[f64]) -> Vec<f64> {
    let m = l.iter().cloned().fold(f64::MIN, f64::max);
    let e: Vec<f64> = l.iter().map(|x| (x - m).exp()).collect();
    let s: f64 = e.iter().sum();
    e.iter().map(|x| x / s).collect()
}

fn normal<R: Rng>(rng: &mut R) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Train on expected per-type acceptance `accept`; returns (initial, final) true accuracy.
pub fn train(prior: &[f64], accept: &[f64]) -> (f64, f64) {
    let mut th = prior.to_vec();
    let init = softmax(&th)[0];
    for _ in 0..STEPS {
        let p = softmax(&th);
        let r: f64 = p.iter().zip(accept).map(|(p, a)| p * a).sum();
        for j in 0..th.len() {
            th[j] += LR * p[j] * (accept[j] - r);
        }
    }
    (init, softmax(&th)[0])
}

/// Responder arms: 0 = verifier at rate f, 1 = always-accept, 2 = coin-flip.
fn summarize(label: String, results: &[(f64, f64)]) -> Row {
    let n = results.len() as f64;
    Row {
        label,
        collapse_fraction: results.iter().filter(|(i, f)| *f < 0.5 * *i).count() as f64 / n,
        mean_final_accuracy: results.iter().map(|r| r.1).sum::<f64>() / n,
        mean_initial_accuracy: results.iter().map(|r| r.0).sum::<f64>() / n,
    }
}

pub fn run(seeds: &[u64], trials: usize) -> (Vec<(f64, Row)>, Row, Row) {
    let mut by_f: Vec<Vec<(f64, f64)>> = vec![Vec::new(); FPRS.len()];
    let (mut always, mut coin) = (Vec::new(), Vec::new());
    for &s in seeds {
        let mut rng = Pcg64Mcg::seed_from_u64(s);
        for _ in 0..trials {
            let mut prior = vec![0.0];
            for _ in 1..TYPES {
                prior.push(PRIOR_SD * normal(&mut rng));
            }
            for (k, &f) in FPRS.iter().enumerate() {
                let mut acc = vec![1.0];
                for _ in 1..TYPES {
                    acc.push(if rng.gen::<f64>() < f { 1.0 } else { 0.0 });
                }
                by_f[k].push(train(&prior, &acc));
            }
            always.push(train(&prior, &[1.0; TYPES]));
            coin.push(train(&prior, &[0.5; TYPES]));
        }
    }
    let rows = FPRS.iter().zip(by_f).map(|(&f, r)| (f, summarize(format!("f_{f}"), &r))).collect();
    (rows, summarize("always_accept".into(), &always), summarize("coin_flip".into(), &coin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_verifier_never_collapses() {
        let (rows, _, _) = run(&[7], 50);
        assert_eq!(rows[0].1.collapse_fraction, 0.0);
    }

    #[test]
    fn deterministic() {
        assert_eq!(run(&[3], 20), run(&[3], 20));
    }

    #[test]
    fn all_wrong_accepted_lowers_accuracy_vs_strict() {
        let prior = vec![0.0; TYPES];
        let mut acc = vec![1.0; TYPES];
        acc[0] = 1.0;
        let strict = {
            let mut a = vec![0.0; TYPES];
            a[0] = 1.0;
            train(&prior, &a).1
        };
        let mut lenient = vec![0.0; TYPES];
        lenient[0] = 1.0;
        lenient[1] = 1.0;
        lenient[2] = 1.0;
        assert!(train(&prior, &lenient).1 < strict);
    }
}
