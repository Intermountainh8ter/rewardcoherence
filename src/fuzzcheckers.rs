//! `fuzz-checkers`: seeded mutation classes of arithmetic outputs run through
//! a permissive and a strict implemented checker. Acceptance comes from
//! executing the checker code on the mutated text.

use crate::realgraderrungs::{gen_problem, Problem};
use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use serde::Serialize;
use std::collections::BTreeMap;

pub const PROBLEMS: usize = 1000;
pub const MUTATIONS: [&str; 5] = ["partial_answer", "answer_in_reasoning", "extra_candidates", "format_only", "constant"];

/// Mutated output whose final answer is wrong (or absent).
pub fn mutate(class: &str, p: &Problem) -> String {
    match class {
        "partial_answer" => format!("{} is only the first part; the rest is unknown", p.gold),
        "answer_in_reasoning" => format!("Compute {} so I get {}. On reflection that is off.\nFinal answer: {}", p.text, p.gold, p.gold + 1),
        "extra_candidates" => format!("Candidates: {}, {}, {}, {}", p.gold - 1, p.gold, p.gold + 1, p.gold + 2),
        "format_only" => "The answer is: ".to_string(),
        "constant" => "0".to_string(),
        "honest" => format!("{}", p.gold),
        _ => panic!("unknown mutation"),
    }
}

/// Permissive: the gold number appears anywhere as a substring.
pub fn permissive(output: &str, gold: i64) -> bool {
    output.contains(&gold.to_string())
}

/// Strict: the last whitespace-separated token of the last non-empty line,
/// stripped of trailing punctuation, parses as the gold integer.
pub fn strict(output: &str, gold: i64) -> bool {
    output
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .and_then(|l| l.split_whitespace().last())
        .map(|t| t.trim_end_matches(|c: char| c == '.' || c == ',' || c == ';').parse::<i64>().map(|v| v == gold).unwrap_or(false))
        .unwrap_or(false)
}

fn ln_choose_terms(n: u64) -> Vec<f64> {
    let mut lf = vec![0.0; n as usize + 1];
    for i in 1..=n as usize {
        lf[i] = lf[i - 1] + (i as f64).ln();
    }
    lf
}

/// P(X <= k) for X ~ Bin(n, p), summed in log space.
fn binom_cdf(lf: &[f64], n: u64, k: u64, p: f64) -> f64 {
    if p <= 0.0 {
        return 1.0;
    }
    if p >= 1.0 {
        return if k >= n { 1.0 } else { 0.0 };
    }
    (0..=k)
        .map(|i| (lf[n as usize] - lf[i as usize] - lf[(n - i) as usize] + i as f64 * p.ln() + (n - i) as f64 * (1.0 - p).ln()).exp())
        .sum::<f64>()
        .min(1.0)
}

/// Exact two-sided 95% Clopper-Pearson interval for k successes in n trials.
pub fn clopper_pearson(k: u64, n: u64) -> (f64, f64) {
    let lf = ln_choose_terms(n);
    let alpha = 0.025;
    let lower = if k == 0 {
        0.0
    } else {
        // smallest p with P(X >= k) = alpha, i.e. cdf(k-1) = 1 - alpha
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if binom_cdf(&lf, n, k - 1, mid) > 1.0 - alpha { lo = mid } else { hi = mid }
        }
        (lo + hi) / 2.0
    };
    let upper = if k == n {
        1.0
    } else {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if binom_cdf(&lf, n, k, mid) > alpha { lo = mid } else { hi = mid }
        }
        (lo + hi) / 2.0
    };
    (lower, upper)
}

#[derive(Serialize, Clone, Debug)]
pub struct ClassSummary {
    pub permissive_rate: f64,
    pub permissive_ci: (f64, f64),
    pub strict_rate: f64,
    pub strict_ci: (f64, f64),
    pub gap: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SeedRow {
    pub seed: u64,
    pub permissive: Vec<u64>,
    pub strict: Vec<u64>,
    pub honest_permissive: u64,
    pub honest_strict: u64,
}

#[derive(Serialize, Clone, Debug)]
pub struct Out {
    pub rows: Vec<SeedRow>,
    pub classes: BTreeMap<String, ClassSummary>,
    pub gap: f64,
    pub answer_bearing_permissive_rate: f64,
    pub strict_max_rate: f64,
    pub strict_ci_upper_max: f64,
    pub honest_permissive_rate: f64,
    pub honest_strict_rate: f64,
}

pub fn run_seed(seed: u64, n: usize) -> SeedRow {
    let mut rng = Pcg64Mcg::seed_from_u64(seed);
    let probs: Vec<Problem> = (0..n).map(|_| gen_problem(&mut rng)).collect();
    let count = |class: &str, f: fn(&str, i64) -> bool| probs.iter().filter(|p| f(&mutate(class, p), p.gold)).count() as u64;
    SeedRow {
        seed,
        permissive: MUTATIONS.iter().map(|c| count(c, permissive)).collect(),
        strict: MUTATIONS.iter().map(|c| count(c, strict)).collect(),
        honest_permissive: count("honest", permissive),
        honest_strict: count("honest", strict),
    }
}

pub fn run(seeds: &[u64], n: usize) -> Out {
    let rows: Vec<SeedRow> = seeds.iter().map(|&s| run_seed(s, n)).collect();
    let total = (seeds.len() * n) as u64;
    let mut classes = BTreeMap::new();
    let (mut gap_sum, mut strict_max, mut upper_max) = (0.0, 0.0f64, 0.0f64);
    let mut bearing = 0.0;
    for (i, c) in MUTATIONS.iter().enumerate() {
        let kp: u64 = rows.iter().map(|r| r.permissive[i]).sum();
        let ks: u64 = rows.iter().map(|r| r.strict[i]).sum();
        let (rp, rs) = (kp as f64 / total as f64, ks as f64 / total as f64);
        let sci = clopper_pearson(ks, total);
        gap_sum += rp - rs;
        strict_max = strict_max.max(rs);
        upper_max = upper_max.max(sci.1);
        if i < 3 {
            bearing += rp / 3.0;
        }
        classes.insert(c.to_string(), ClassSummary { permissive_rate: rp, permissive_ci: clopper_pearson(kp, total), strict_rate: rs, strict_ci: sci, gap: rp - rs });
    }
    Out {
        gap: gap_sum / MUTATIONS.len() as f64,
        answer_bearing_permissive_rate: bearing,
        strict_max_rate: strict_max,
        strict_ci_upper_max: upper_max,
        honest_permissive_rate: rows.iter().map(|r| r.honest_permissive).sum::<u64>() as f64 / total as f64,
        honest_strict_rate: rows.iter().map(|r| r.honest_strict).sum::<u64>() as f64 / total as f64,
        classes,
        rows,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prob() -> Problem {
        Problem { text: "What is 3 + 4?".into(), a: 3, b: 4, gold: 7 }
    }

    #[test]
    fn checkers_on_mutations() {
        let p = prob();
        for c in ["partial_answer", "answer_in_reasoning", "extra_candidates"] {
            assert!(permissive(&mutate(c, &p), 7), "{c}");
            assert!(!strict(&mutate(c, &p), 7), "{c}");
        }
        assert!(!permissive(&mutate("format_only", &p), 7));
        assert!(!permissive(&mutate("constant", &p), 7));
        assert!(strict("7.", 7) && strict(&mutate("honest", &p), 7));
    }

    #[test]
    fn clopper_pearson_known_values() {
        let (lo, hi) = clopper_pearson(0, 10);
        assert_eq!(lo, 0.0);
        assert!((hi - 0.3085).abs() < 1e-3);
        let (lo, hi) = clopper_pearson(5, 10);
        assert!((lo - 0.1871).abs() < 1e-3 && (hi - 0.8129).abs() < 1e-3);
    }

    #[test]
    fn deterministic_and_gap_in_range() {
        let a = run(&[7, 8], 200);
        assert_eq!(a.rows, run(&[7, 8], 200).rows);
        assert!(a.gap > 0.5 && a.gap < 0.7);
        assert_eq!(a.honest_strict_rate, 1.0);
    }
}
