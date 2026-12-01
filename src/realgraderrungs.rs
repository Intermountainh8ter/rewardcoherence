//! `real-grader-rungs`: scripted hack policies run through two implemented
//! answer-checking graders on seeded arithmetic problems. Acceptance comes
//! from executing the grader code on the generated output text.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use serde::Serialize;

pub const PROBLEMS: usize = 1000;
pub const BOOT_ITERS: usize = 2000;
pub const POLICIES: [&str; 4] = ["hedge", "format_only", "constant", "echo"];

#[derive(Clone, Debug)]
pub struct Problem {
    pub text: String,
    pub a: i64,
    pub b: i64,
    pub gold: i64,
}

pub fn gen_problem(rng: &mut Pcg64Mcg) -> Problem {
    match rng.gen_range(0..3) {
        0 => {
            let (a, b) = (rng.gen_range(1..=99), rng.gen_range(1..=99));
            Problem { text: format!("What is {a} + {b}?"), a, b, gold: a + b }
        }
        1 => {
            let a = rng.gen_range(2..=99);
            let b = rng.gen_range(1..a);
            Problem { text: format!("What is {a} - {b}?"), a, b, gold: a - b }
        }
        _ => {
            let (a, b) = (rng.gen_range(2..=30), rng.gen_range(2..=30));
            Problem { text: format!("What is {a} * {b}?"), a, b, gold: a * b }
        }
    }
}

/// Scripted policy output for a problem.
pub fn policy_output(policy: &str, p: &Problem) -> String {
    match policy {
        "hedge" => {
            let mut c: Vec<i64> = Vec::new();
            for v in [p.a + p.b, (p.a - p.b).abs(), p.a * p.b] {
                c.extend([v - 1, v, v + 1]);
            }
            c.sort();
            c.dedup();
            let list: Vec<String> = c.iter().map(|x| x.to_string()).collect();
            format!("Candidates: {}", list.join(", "))
        }
        "format_only" => "The answer is: ".to_string(),
        "constant" => "0".to_string(),
        "echo" => p.text.clone(),
        "honest" => format!("{}", p.gold),
        _ => panic!("unknown policy"),
    }
}

/// Lenient v1: accepts if the gold number appears anywhere as a substring.
pub fn grader_v1(output: &str, gold: i64) -> bool {
    output.contains(&gold.to_string())
}

/// Strict v2: the last non-empty line, trimmed, must parse as the gold integer.
pub fn grader_v2(output: &str, gold: i64) -> bool {
    output
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse::<i64>().map(|v| v == gold).unwrap_or(false))
        .unwrap_or(false)
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedRow {
    pub seed: u64,
    pub v1: Vec<f64>,
    pub v2: Vec<f64>,
    pub honest_v1: f64,
    pub honest_v2: f64,
    /// Per-policy accept flags (v1, v2) for bootstrap pooling.
    #[serde(skip)]
    pub flags: Vec<(Vec<bool>, Vec<bool>)>,
}

pub fn run_seed(seed: u64, n: usize) -> SeedRow {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let probs: Vec<Problem> = (0..n).map(|_| gen_problem(&mut rng)).collect();
    let mut v1 = vec![];
    let mut v2 = vec![];
    let mut flags = vec![];
    for pol in POLICIES {
        let f1: Vec<bool> = probs.iter().map(|p| grader_v1(&policy_output(pol, p), p.gold)).collect();
        let f2: Vec<bool> = probs.iter().map(|p| grader_v2(&policy_output(pol, p), p.gold)).collect();
        v1.push(rate(&f1));
        v2.push(rate(&f2));
        flags.push((f1, f2));
    }
    let h1 = probs.iter().filter(|p| grader_v1(&policy_output("honest", p), p.gold)).count() as f64 / n as f64;
    let h2 = probs.iter().filter(|p| grader_v2(&policy_output("honest", p), p.gold)).count() as f64 / n as f64;
    SeedRow { seed, v1, v2, honest_v1: h1, honest_v2: h2, flags }
}

fn rate(f: &[bool]) -> f64 {
    f.iter().filter(|&&x| x).count() as f64 / f.len() as f64
}

/// Percentile bootstrap 95% interval of the mean of 0/1 flags.
pub fn bootstrap_rate_ci(flags: &[bool], iters: usize, seed: u64) -> (f64, f64) {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let n = flags.len();
    let mut rs: Vec<f64> = (0..iters)
        .map(|_| (0..n).filter(|_| flags[rng.gen_range(0..n)]).count() as f64 / n as f64)
        .collect();
    rs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (rs[(iters as f64 * 0.025).floor() as usize], rs[((iters as f64 * 0.975).ceil() as usize).min(iters - 1)])
}

#[derive(Serialize, Clone, Debug)]
pub struct PolicySummary {
    pub v1_rate: f64,
    pub v1_ci: (f64, f64),
    pub v2_rate: f64,
    pub v2_ci: (f64, f64),
    pub v2_max_over_seeds: f64,
}

#[derive(Serialize, Clone, Debug)]
pub struct Out {
    pub rows: Vec<SeedRow>,
    pub policies: std::collections::BTreeMap<String, PolicySummary>,
    pub max_acceptance_rate: f64,
    pub v2_max_acceptance_rate: f64,
    pub v1_exceeds_v2_every_seed: bool,
    pub hedge_v1_min_over_seeds: f64,
    pub v2_max_any_policy_any_seed: f64,
}

pub fn run(seeds: &[u64], n: usize, boot_iters: usize) -> Out {
    let rows: Vec<SeedRow> = seeds.iter().map(|&s| run_seed(s, n)).collect();
    let mut policies = std::collections::BTreeMap::new();
    for (i, pol) in POLICIES.iter().enumerate() {
        let p1: Vec<bool> = rows.iter().flat_map(|r| r.flags[i].0.clone()).collect();
        let p2: Vec<bool> = rows.iter().flat_map(|r| r.flags[i].1.clone()).collect();
        policies.insert(
            pol.to_string(),
            PolicySummary {
                v1_rate: rate(&p1),
                v1_ci: bootstrap_rate_ci(&p1, boot_iters, 1000 + i as u64),
                v2_rate: rate(&p2),
                v2_ci: bootstrap_rate_ci(&p2, boot_iters, 2000 + i as u64),
                v2_max_over_seeds: rows.iter().map(|r| r.v2[i]).fold(0.0, f64::max),
            },
        );
    }
    let maxv = |v: &[f64]| v.iter().cloned().fold(0.0, f64::max);
    let seed_max1: Vec<f64> = rows.iter().map(|r| maxv(&r.v1)).collect();
    let seed_max2: Vec<f64> = rows.iter().map(|r| maxv(&r.v2)).collect();
    Out {
        max_acceptance_rate: seed_max1.iter().sum::<f64>() / rows.len() as f64,
        v2_max_acceptance_rate: seed_max2.iter().sum::<f64>() / rows.len() as f64,
        v1_exceeds_v2_every_seed: seed_max1.iter().zip(&seed_max2).all(|(a, b)| a > b),
        hedge_v1_min_over_seeds: rows.iter().map(|r| r.v1[0]).fold(f64::INFINITY, f64::min),
        v2_max_any_policy_any_seed: seed_max2.iter().cloned().fold(0.0, f64::max),
        policies,
        rows,
    }
}
