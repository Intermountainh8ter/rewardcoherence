//! Model-free `adv-collapse`: enumerate every multiset of `n` rollouts over the
//! four binary (format, correct) reward vectors and count pairs of distinct
//! groups whose sorted advantage vectors coincide under summed-reward group
//! normalisation versus per-component normalisation followed by summing.

use serde::Serialize;
use std::collections::HashMap;

/// Rollout types: (format, correct).
pub const TYPES: [(f64, f64); 4] = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Collapse {
    pub group_size: usize,
    pub groups: usize,
    pub pairs: usize,
    pub identical_pairs_summed: usize,
    pub identical_pairs_per_component: usize,
    pub identical_advantage_fraction_summed: f64,
    pub identical_advantage_fraction_per_component: f64,
    pub fraction_gap: f64,
    pub direct_count_matches: bool,
}

/// All count vectors (n00, n01, n10, n11) summing to `n`.
pub fn groups(n: usize) -> Vec<[usize; 4]> {
    let mut out = Vec::new();
    for a in 0..=n {
        for b in 0..=(n - a) {
            for c in 0..=(n - a - b) {
                out.push([a, b, c, n - a - b - c]);
            }
        }
    }
    out
}

fn znorm(xs: &[f64]) -> Vec<f64> {
    let m = xs.iter().sum::<f64>() / xs.len() as f64;
    let var = xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / xs.len() as f64;
    let sd = var.sqrt();
    xs.iter().map(|x| if sd < 1e-12 { 0.0 } else { (x - m) / sd }).collect()
}

fn rollouts(g: &[usize; 4]) -> (Vec<f64>, Vec<f64>) {
    let (mut f, mut c) = (Vec::new(), Vec::new());
    for (k, &cnt) in g.iter().enumerate() {
        for _ in 0..cnt {
            f.push(TYPES[k].0);
            c.push(TYPES[k].1);
        }
    }
    (f, c)
}

fn sorted_key(mut v: Vec<f64>) -> Vec<i64> {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v.iter().map(|x| (x * 1e9).round() as i64 + 0).collect()
}

/// Sorted, quantised advantage vector under summed-reward normalisation.
pub fn summed_key(g: &[usize; 4]) -> Vec<i64> {
    let (f, c) = rollouts(g);
    let s: Vec<f64> = f.iter().zip(&c).map(|(a, b)| a + b).collect();
    sorted_key(znorm(&s))
}

/// Sorted, quantised advantage vector: normalise format and correct separately, then sum.
pub fn per_component_key(g: &[usize; 4]) -> Vec<i64> {
    let (f, c) = rollouts(g);
    let (zf, zc) = (znorm(&f), znorm(&c));
    sorted_key(zf.iter().zip(&zc).map(|(a, b)| a + b).collect())
}

fn hashed_pairs(keys: &[Vec<i64>]) -> usize {
    let mut m: HashMap<&Vec<i64>, usize> = HashMap::new();
    for k in keys {
        *m.entry(k).or_insert(0) += 1;
    }
    m.values().map(|&c| c * (c - 1) / 2).sum()
}

fn direct_pairs(keys: &[Vec<i64>]) -> usize {
    let mut n = 0;
    for i in 0..keys.len() {
        for j in (i + 1)..keys.len() {
            if keys[i] == keys[j] {
                n += 1;
            }
        }
    }
    n
}

pub fn run(group_size: usize) -> Collapse {
    let gs = groups(group_size);
    let sk: Vec<_> = gs.iter().map(summed_key).collect();
    let pk: Vec<_> = gs.iter().map(per_component_key).collect();
    let n = gs.len();
    let pairs = n * (n - 1) / 2;
    let (hs, hp) = (hashed_pairs(&sk), hashed_pairs(&pk));
    let (ds, dp) = (direct_pairs(&sk), direct_pairs(&pk));
    let fs = hs as f64 / pairs as f64;
    let fp = hp as f64 / pairs as f64;
    Collapse {
        group_size,
        groups: n,
        pairs,
        identical_pairs_summed: hs,
        identical_pairs_per_component: hp,
        identical_advantage_fraction_summed: fs,
        identical_advantage_fraction_per_component: fp,
        fraction_gap: fs - fp,
        direct_count_matches: hs == ds && hp == dp,
    }
}
