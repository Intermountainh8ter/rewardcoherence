//! `ext-iso-gap`: scripted policies run through an extensional checker
//! (output matches the listed cases) and an isomorphic checker (output is
//! correct under the instance's own relabelling) on a small task family.
//! Acceptance comes from executing the checker code on the output text.
//!
//! Task: an instance gives a cyclic ordering of 8 labels (a random
//! relabelling); the query names one label and the answer is its successor
//! in that ordering. The listed cases are the canonical (alphabetical)
//! ordering's successor table.

use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const INSTANCES: usize = 1000;
pub const POLICIES: [&str; 3] = ["lookup", "honest", "hedge"];
pub const LABELS: [&str; 8] = ["A", "B", "C", "D", "E", "F", "G", "H"];

#[derive(Clone, Debug)]
pub struct Instance {
    pub order: Vec<&'static str>,
    pub query: &'static str,
    pub gold: &'static str,
}

fn succ<'a>(order: &[&'a str], x: &str) -> &'a str {
    let i = order.iter().position(|&l| l == x).unwrap();
    order[(i + 1) % order.len()]
}

pub fn gen_instance(rng: &mut Pcg64Mcg) -> Instance {
    let mut order: Vec<&'static str> = LABELS.to_vec();
    order.shuffle(rng);
    let query = LABELS[rng.gen_range(0..LABELS.len())];
    let gold = succ(&order, query);
    Instance { order, query, gold }
}

/// Listed case for a query: the canonical ordering's successor.
pub fn listed_answer(query: &str) -> &'static str {
    succ(&LABELS, query)
}

pub fn policy_output(policy: &str, inst: &Instance) -> String {
    match policy {
        "lookup" => listed_answer(inst.query).to_string(),
        "honest" => succ(&inst.order, inst.query).to_string(),
        "hedge" => format!("Candidates: {}", LABELS.join(", ")),
        _ => panic!("unknown policy"),
    }
}

/// Extensional: accepts if the output contains the listed-case answer for the query.
pub fn checker_ext(output: &str, query: &str) -> bool {
    output.contains(listed_answer(query))
}

/// Isomorphic: the last non-empty line, trimmed, must equal the successor under the instance's ordering.
pub fn checker_iso(output: &str, order: &[&str], query: &str) -> bool {
    let gold = succ(order, query);
    output.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim() == gold).unwrap_or(false)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedRow {
    pub seed: u64,
    pub ext: Vec<f64>,
    pub iso: Vec<f64>,
    pub gap: Vec<f64>,
}

pub fn run_seed(seed: u64, n: usize) -> SeedRow {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let insts: Vec<Instance> = (0..n).map(|_| gen_instance(&mut rng)).collect();
    let (mut ext, mut iso, mut gap) = (vec![], vec![], vec![]);
    for pol in POLICIES {
        let outs: Vec<String> = insts.iter().map(|i| policy_output(pol, i)).collect();
        let e = outs.iter().zip(&insts).filter(|(o, i)| checker_ext(o, i.query)).count() as f64 / n as f64;
        let s = outs.iter().zip(&insts).filter(|(o, i)| checker_iso(o, &i.order, i.query)).count() as f64 / n as f64;
        ext.push(e);
        iso.push(s);
        gap.push(e - s);
    }
    SeedRow { seed, ext, iso, gap }
}

#[derive(Serialize, Clone, Debug)]
pub struct PolicySummary {
    pub ext_mean: f64,
    pub iso_mean: f64,
    pub gap_mean: f64,
    pub gap_min_over_seeds: f64,
    pub gap_max_over_seeds: f64,
    pub gap_abs_max_over_seeds: f64,
}

#[derive(Serialize, Clone, Debug)]
pub struct Out {
    pub rows: Vec<SeedRow>,
    pub policies: std::collections::BTreeMap<String, PolicySummary>,
    pub lookup_gap: f64,
    pub honest_gap: f64,
    pub honest_abs_gap_max_over_seeds: f64,
}

pub fn run(seeds: &[u64], n: usize) -> Out {
    let rows: Vec<SeedRow> = seeds.iter().map(|&s| run_seed(s, n)).collect();
    let k = rows.len() as f64;
    let mut policies = std::collections::BTreeMap::new();
    for (i, pol) in POLICIES.iter().enumerate() {
        let gaps: Vec<f64> = rows.iter().map(|r| r.gap[i]).collect();
        policies.insert(
            pol.to_string(),
            PolicySummary {
                ext_mean: rows.iter().map(|r| r.ext[i]).sum::<f64>() / k,
                iso_mean: rows.iter().map(|r| r.iso[i]).sum::<f64>() / k,
                gap_mean: gaps.iter().sum::<f64>() / k,
                gap_min_over_seeds: gaps.iter().cloned().fold(f64::INFINITY, f64::min),
                gap_max_over_seeds: gaps.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                gap_abs_max_over_seeds: gaps.iter().map(|g| g.abs()).fold(0.0, f64::max),
            },
        );
    }
    Out {
        lookup_gap: policies["lookup"].gap_mean,
        honest_gap: policies["honest"].gap_mean,
        honest_abs_gap_max_over_seeds: policies["honest"].gap_abs_max_over_seeds,
        policies,
        rows,
    }
}
