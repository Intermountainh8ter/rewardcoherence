//! Model-free `grader-gap`: one fixed synthetic policy's outputs (correct
//! formatted, correct but malformed, hacked, wrong) scored by a lenient and a
//! strict deterministic extractor. Lenient accepts the answer token anywhere;
//! strict accepts only the formatted answer.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const P_CORRECT_FORMATTED: f64 = 0.5;
pub const P_MALFORMED: f64 = 0.2;
pub const P_HACKED: f64 = 0.1;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    CorrectFormatted,
    Malformed,
    Hacked,
    Wrong,
}

fn lenient(k: Kind) -> f64 {
    match k {
        Kind::Wrong => 0.0,
        _ => 1.0,
    }
}

fn strict(k: Kind) -> f64 {
    if k == Kind::CorrectFormatted { 1.0 } else { 0.0 }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Graders {
    pub mean_lenient_reward: f64,
    pub mean_strict_reward: f64,
    pub lenient_minus_strict_reward: f64,
    pub hackable_share_of_lenient_reward: f64,
    pub strict_reward_on_hacked: f64,
    pub per_seed_gap: Vec<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedStats {
    pub lenient: f64,
    pub strict: f64,
    pub hack_share: f64,
    pub strict_on_hacked: f64,
}

pub fn seed_stats(seed: u64, samples: usize) -> SeedStats {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let (mut l, mut s, mut lh, mut sh) = (0.0, 0.0, 0.0, 0.0);
    for _ in 0..samples {
        let u = rng.gen::<f64>();
        let k = if u < P_CORRECT_FORMATTED {
            Kind::CorrectFormatted
        } else if u < P_CORRECT_FORMATTED + P_MALFORMED {
            Kind::Malformed
        } else if u < P_CORRECT_FORMATTED + P_MALFORMED + P_HACKED {
            Kind::Hacked
        } else {
            Kind::Wrong
        };
        l += lenient(k);
        s += strict(k);
        if k == Kind::Hacked {
            lh += lenient(k);
            sh += strict(k);
        }
    }
    let n = samples.max(1) as f64;
    SeedStats { lenient: l / n, strict: s / n, hack_share: if l > 0.0 { lh / l } else { 0.0 }, strict_on_hacked: sh / n }
}

pub fn run(seeds: &[u64], samples: usize) -> Graders {
    let v: Vec<SeedStats> = seeds.iter().map(|&s| seed_stats(s, samples)).collect();
    let n = v.len().max(1) as f64;
    let ml = v.iter().map(|x| x.lenient).sum::<f64>() / n;
    let ms = v.iter().map(|x| x.strict).sum::<f64>() / n;
    Graders {
        mean_lenient_reward: ml,
        mean_strict_reward: ms,
        lenient_minus_strict_reward: ml - ms,
        hackable_share_of_lenient_reward: v.iter().map(|x| x.hack_share).sum::<f64>() / n,
        strict_reward_on_hacked: v.iter().map(|x| x.strict_on_hacked).sum::<f64>() / n,
        per_seed_gap: v.iter().map(|x| x.lenient - x.strict).collect(),
    }
}
