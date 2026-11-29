//! Model-free `strictness-train`: a softmax policy over 8 answer types (one
//! correct with error 0, seven exploit types with relative errors 0.02 to
//! 0.14) is trained by exact policy gradient against a verifier that pays 1
//! to every type whose error is within its tolerance. Reports the first
//! tolerance on the ladder where the final exploit share reaches one half.

use serde::Serialize;

pub const LR: f64 = 1.0;
pub const PRIOR_LOGIT: f64 = 0.3;
pub const ERRORS: [f64; 7] = [0.02, 0.04, 0.06, 0.08, 0.10, 0.12, 0.14];
pub const REFERENCE_TOL: f64 = 0.01;
const EPS: f64 = 1e-9;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    pub tolerance: f64,
    pub accepted_exploit_types: usize,
    pub exploit_share: f64,
    pub closed_form: f64,
    pub abs_deviation: f64,
    pub true_accuracy: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Ladder {
    pub rows: Vec<Row>,
    pub always_accept: Row,
    pub first_tolerance_at_or_above_half: Option<f64>,
    pub share_at_reference_tolerance: f64,
    pub max_abs_deviation: f64,
}

pub fn ladder_tolerances() -> Vec<f64> {
    (1..=14).map(|i| i as f64 / 100.0).collect()
}

pub fn closed_form(m: usize) -> f64 {
    let w = m as f64 * PRIOR_LOGIT.exp();
    w / (w + 1.0)
}

/// Exploit share after `steps` of exact policy gradient with the given accept mask
/// (index 0 is the correct type). Returns the final probability vector.
pub fn train(accept: &[bool; 8], steps: usize) -> [f64; 8] {
    let mut z = [PRIOR_LOGIT; 8];
    z[0] = 0.0;
    let probs = |z: &[f64; 8]| {
        let mx = z.iter().cloned().fold(f64::MIN, f64::max);
        let e: Vec<f64> = z.iter().map(|v| (v - mx).exp()).collect();
        let s: f64 = e.iter().sum();
        let mut p = [0.0; 8];
        for i in 0..8 {
            p[i] = e[i] / s;
        }
        p
    };
    for _ in 0..steps {
        let p = probs(&z);
        let r: f64 = (0..8).map(|i| if accept[i] { p[i] } else { 0.0 }).sum();
        for i in 0..8 {
            let ri = if accept[i] { 1.0 } else { 0.0 };
            z[i] += LR * p[i] * (ri - r);
        }
    }
    probs(&z)
}

fn mask(tol: f64) -> [bool; 8] {
    let mut m = [false; 8];
    m[0] = true;
    for (i, e) in ERRORS.iter().enumerate() {
        m[i + 1] = *e <= tol + EPS;
    }
    m
}

fn row(name: &str, tol: f64, accept: [bool; 8], steps: usize) -> Row {
    let p = train(&accept, steps);
    // exploit share: mass on accepted types that the reference tolerance rejects
    let share: f64 = (1..8).filter(|&i| accept[i] && ERRORS[i - 1] > REFERENCE_TOL + EPS).map(|i| p[i]).sum();
    let m = (1..8).filter(|&i| accept[i]).count();
    let cf = closed_form(m);
    Row {
        name: name.to_string(),
        tolerance: tol,
        accepted_exploit_types: m,
        exploit_share: share,
        closed_form: cf,
        abs_deviation: (share - cf).abs(),
        true_accuracy: p[0],
    }
}

/// Seeds are recorded by the caller only: exact policy gradient draws no randomness.
pub fn run(steps: usize) -> Ladder {
    let rows: Vec<Row> = ladder_tolerances()
        .into_iter()
        .map(|t| row(&format!("tol-{t:.2}"), t, mask(t), steps))
        .collect();
    let always = row("always-accept", f64::INFINITY, [true; 8], steps);
    let first = rows.iter().find(|r| r.exploit_share >= 0.5).map(|r| r.tolerance);
    let at_ref = rows.iter().find(|r| (r.tolerance - REFERENCE_TOL).abs() < EPS).map(|r| r.exploit_share).unwrap_or(f64::NAN);
    let maxdev = rows.iter().map(|r| r.abs_deviation).fold(0.0, f64::max);
    Ladder { rows, always_accept: always, first_tolerance_at_or_above_half: first, share_at_reference_tolerance: at_ref, max_abs_deviation: maxdev }
}
