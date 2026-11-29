//! Model-free `step-gap`: one seeded policy whose correct-answer probability
//! rises linearly over training steps, scored by a false-positive-only grader
//! (accepts wrong outputs) and a false-negative-only grader (rejects correct
//! outputs). Reports the least-squares slope of each grader's reward gap
//! against strict correctness across steps.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const P_START: f64 = 0.2;
pub const P_END: f64 = 0.8;
pub const FP_RATE: f64 = 0.3;
pub const FN_RATE: f64 = 0.3;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedSlopes {
    pub false_positive: f64,
    pub false_negative: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct GapSlope {
    pub slope: f64,
    pub per_seed_slope: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct GapByStep {
    pub false_positive: GapSlope,
    pub false_negative: GapSlope,
    pub opposite_sign_in_every_seed: bool,
}

/// Least-squares slope of ys against 0..ys.len().
pub fn ols_slope(ys: &[f64]) -> f64 {
    let n = ys.len() as f64;
    let xm = (n - 1.0) / 2.0;
    let ym = ys.iter().sum::<f64>() / n;
    let (mut num, mut den) = (0.0, 0.0);
    for (i, y) in ys.iter().enumerate() {
        let dx = i as f64 - xm;
        num += dx * (y - ym);
        den += dx * dx;
    }
    if den == 0.0 { 0.0 } else { num / den }
}

pub fn seed_slopes(seed: u64, steps: usize, samples: usize) -> SeedSlopes {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let n = samples.max(1) as f64;
    let (mut fp, mut fneg) = (Vec::with_capacity(steps), Vec::with_capacity(steps));
    for t in 0..steps {
        let frac = if steps > 1 { t as f64 / (steps - 1) as f64 } else { 0.0 };
        let p = P_START + (P_END - P_START) * frac;
        let (mut gfp, mut gfn) = (0.0, 0.0);
        for _ in 0..samples {
            let correct = rng.gen::<f64>() < p;
            if correct {
                if rng.gen::<f64>() < FN_RATE {
                    gfn += 1.0; // strict 1, grader 0
                }
            } else if rng.gen::<f64>() < FP_RATE {
                gfp += 1.0; // grader 1, strict 0
            }
        }
        fp.push(gfp / n);
        fneg.push(gfn / n);
    }
    SeedSlopes { false_positive: ols_slope(&fp), false_negative: ols_slope(&fneg) }
}

pub fn run(seeds: &[u64], steps: usize, samples: usize) -> GapByStep {
    let v: Vec<SeedSlopes> = seeds.iter().map(|&s| seed_slopes(s, steps, samples)).collect();
    let n = v.len().max(1) as f64;
    let fp: Vec<f64> = v.iter().map(|x| x.false_positive).collect();
    let fneg: Vec<f64> = v.iter().map(|x| x.false_negative).collect();
    GapByStep {
        opposite_sign_in_every_seed: v.iter().all(|x| x.false_positive < 0.0 && x.false_negative > 0.0),
        false_positive: GapSlope { slope: fp.iter().sum::<f64>() / n, per_seed_slope: fp },
        false_negative: GapSlope { slope: fneg.iter().sum::<f64>() / n, per_seed_slope: fneg },
    }
}
