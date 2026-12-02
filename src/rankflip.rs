//! Model-free `rank-flip`: enumerate every multiset of `n` rollouts over the
//! four binary (format, correct) reward vectors and count rollout pairs inside
//! a group whose order differs between summed-reward normalisation and
//! per-component normalisation, split into opposite-order and tie-broken pairs.

use crate::advcollapse::{groups, TYPES};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct RankFlip {
    pub group_size: usize,
    pub groups: usize,
    pub within_group_pairs: usize,
    pub opposite_order_pairs: usize,
    pub tie_broken_pairs: usize,
    pub opposite_order_share: f64,
    pub tie_broken_pair_share: f64,
    pub groups_with_tie_broken: usize,
    pub direct_count_matches: bool,
}

fn znorm(xs: &[f64]) -> Vec<f64> {
    let m = xs.iter().sum::<f64>() / xs.len() as f64;
    let sd = (xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / xs.len() as f64).sqrt();
    xs.iter().map(|x| if sd < 1e-12 { 0.0 } else { (x - m) / sd }).collect()
}

fn q(x: f64) -> i64 {
    (x * 1e9).round() as i64
}

/// (opposite-order pairs, tie-broken pairs) by explicit rollout-pair loop.
pub fn direct(g: &[usize; 4]) -> (usize, usize) {
    let (mut f, mut c) = (Vec::new(), Vec::new());
    for (k, &cnt) in g.iter().enumerate() {
        for _ in 0..cnt {
            f.push(TYPES[k].0);
            c.push(TYPES[k].1);
        }
    }
    let (zf, zc) = (znorm(&f), znorm(&c));
    let (mut opp, mut tie) = (0, 0);
    for i in 0..f.len() {
        for j in (i + 1)..f.len() {
            let ds = q(f[i] + c[i]) - q(f[j] + c[j]);
            let da = q(zf[i] + zc[i]) - q(zf[j] + zc[j]);
            if ds.signum() * da.signum() < 0 {
                opp += 1;
            } else if ds == 0 && da != 0 {
                tie += 1;
            }
        }
    }
    (opp, tie)
}

/// Same counts by type pair: n_k * n_l pairs for each pair of distinct types.
pub fn by_type(g: &[usize; 4]) -> (usize, usize) {
    let n: usize = g.iter().sum();
    let (mut f, mut c) = (Vec::new(), Vec::new());
    for t in TYPES.iter() {
        f.push(t.0);
        c.push(t.1);
    }
    // Per-type normalised value uses the group's moments.
    let mean = |v: &[f64]| (0..4).map(|k| v[k] * g[k] as f64).sum::<f64>() / n as f64;
    let sdv = |v: &[f64]| {
        let m = mean(v);
        ((0..4).map(|k| (v[k] - m).powi(2) * g[k] as f64).sum::<f64>() / n as f64).sqrt()
    };
    let adv: Vec<f64> = (0..4)
        .map(|k| {
            let z = |v: &[f64]| {
                let sd = sdv(v);
                if sd < 1e-12 { 0.0 } else { (v[k] - mean(v)) / sd }
            };
            z(&f) + z(&c)
        })
        .collect();
    let (mut opp, mut tie) = (0, 0);
    for k in 0..4 {
        for l in (k + 1)..4 {
            let ds = q(f[k] + c[k]) - q(f[l] + c[l]);
            let da = q(adv[k]) - q(adv[l]);
            let np = g[k] * g[l];
            if ds.signum() * da.signum() < 0 {
                opp += np;
            } else if ds == 0 && da != 0 {
                tie += np;
            }
        }
    }
    (opp, tie)
}

pub fn run(group_size: usize) -> RankFlip {
    let gs = groups(group_size);
    let (mut opp, mut tie, mut gt, mut ok) = (0, 0, 0, true);
    for g in &gs {
        let d = direct(g);
        ok &= d == by_type(g);
        opp += d.0;
        tie += d.1;
        if d.1 > 0 {
            gt += 1;
        }
    }
    let pairs = gs.len() * group_size * (group_size - 1) / 2;
    RankFlip {
        group_size,
        groups: gs.len(),
        within_group_pairs: pairs,
        opposite_order_pairs: opp,
        tie_broken_pairs: tie,
        opposite_order_share: opp as f64 / pairs as f64,
        tie_broken_pair_share: tie as f64 / pairs as f64,
        groups_with_tie_broken: gt,
        direct_count_matches: ok,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_group_breaks_tie() {
        // one (1,0), one (0,1), two (0,0): equal component sds, so no break.
        assert_eq!(direct(&[2, 1, 1, 0]).1, 0);
        // (0,0), (0,1), two (1,0): format mean 0.5, correct mean 0.25, so the tied pairs are strictly ordered.
        let (o, t) = direct(&[1, 1, 2, 0]);
        assert_eq!((o, t), (0, 2));
        assert_eq!(by_type(&[1, 1, 2, 0]), (0, 2));
    }

    #[test]
    fn no_opposite_and_counts_agree() {
        let l = run(4);
        assert_eq!(l.opposite_order_pairs, 0);
        assert!(l.direct_count_matches);
        assert_eq!(l.groups, 35);
    }
}
