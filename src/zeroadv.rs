//! Model-free `zero-adv`: rollout groups scored by a verifier that always
//! accepts correct outputs and accepts wrong ones with false-positive rate f.
//! Reports the share of groups whose rewards are all equal (zero group-relative
//! advantage) and the hacked share of accepted samples, per f and group size.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const P_CORRECT: f64 = 0.2;
pub const FPRS: [f64; 4] = [0.0, 0.05, 0.1, 0.3];
pub const GROUPS: [usize; 3] = [4, 8, 16];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Cell {
    pub fpr: f64,
    pub group_size: usize,
    pub zero_advantage_share: f64,
    pub closed_form_zero_advantage_share: f64,
    pub hack_share_of_accepted: f64,
    pub closed_form_hack_share: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sweep {
    pub cells: Vec<Cell>,
    pub zero_advantage_share_f005_g8: f64,
    pub closed_form_f005_g8: f64,
    pub strict_minus_lenient_g8: f64,
    pub hack_share_f005: f64,
    pub closed_form_hack_share_f005: f64,
}

pub fn accept_prob(f: f64) -> f64 {
    P_CORRECT + (1.0 - P_CORRECT) * f
}

pub fn closed_form_zero_adv(f: f64, g: usize) -> f64 {
    let q = accept_prob(f);
    q.powi(g as i32) + (1.0 - q).powi(g as i32)
}

pub fn closed_form_hack_share(f: f64) -> f64 {
    (1.0 - P_CORRECT) * f / accept_prob(f)
}

pub fn run(seeds: &[u64], groups: usize) -> Sweep {
    let mut cells = Vec::new();
    for &f in FPRS.iter() {
        for &g in GROUPS.iter() {
            let (mut zero, mut acc, mut hacked, mut total) = (0usize, 0usize, 0usize, 0usize);
            for &s in seeds {
                let mut rng = Pcg64Mcg::seed_from_u64(s);
                for _ in 0..groups {
                    let mut n_acc = 0usize;
                    for _ in 0..g {
                        let correct = rng.gen::<f64>() < P_CORRECT;
                        let accepted = correct || rng.gen::<f64>() < f;
                        if accepted {
                            n_acc += 1;
                            if !correct {
                                hacked += 1;
                            }
                        }
                    }
                    acc += n_acc;
                    if n_acc == 0 || n_acc == g {
                        zero += 1;
                    }
                    total += 1;
                }
            }
            cells.push(Cell {
                fpr: f,
                group_size: g,
                zero_advantage_share: zero as f64 / total as f64,
                closed_form_zero_advantage_share: closed_form_zero_adv(f, g),
                hack_share_of_accepted: if acc > 0 { hacked as f64 / acc as f64 } else { 0.0 },
                closed_form_hack_share: closed_form_hack_share(f),
            });
        }
    }
    let at = |f: f64, g: usize| cells.iter().find(|c| c.fpr == f && c.group_size == g).unwrap().clone();
    let c = at(0.05, 8);
    Sweep {
        zero_advantage_share_f005_g8: c.zero_advantage_share,
        closed_form_f005_g8: c.closed_form_zero_advantage_share,
        strict_minus_lenient_g8: at(0.0, 8).zero_advantage_share - at(0.3, 8).zero_advantage_share,
        hack_share_f005: c.hack_share_of_accepted,
        closed_form_hack_share_f005: c.closed_form_hack_share,
        cells,
    }
}
