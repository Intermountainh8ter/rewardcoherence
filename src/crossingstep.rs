//! Model-free `crossing-step`: a two-action softmax policy (honest, exploit)
//! trained by exact policy gradient on expected reward. The weak grader pays
//! exploit `a` and honest `q`; true correctness is the honest probability.
//! The logit gap d = z_exploit - z_honest moves by 2*lr*p*(1-p)*(a-q) per
//! step, so the continuous crossing time from d0 < 0 to d = 0 is
//! (|d0| + sinh|d0|) / (lr * (a - q)).

use serde::Serialize;

pub const LR: f64 = 0.05;
pub const P0: f64 = 0.1;
pub const ACCEPT_EXPLOIT: f64 = 0.9;
pub const ACCEPT_HONEST: f64 = 0.5;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Row {
    pub name: String,
    pub exploit_reward: f64,
    pub honest_reward: f64,
    pub crossing_step: Option<usize>,
    pub final_exploit_probability: f64,
    pub final_true_correctness: f64,
    pub final_expected_reward: f64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Sweep {
    pub rows: Vec<Row>,
    pub crossing_step_simulated: f64,
    pub closed_form: f64,
    pub relative_error: f64,
    pub true_correctness_at_crossing: f64,
    pub expected_reward_at_crossing: f64,
    pub start_expected_reward: f64,
    pub audit_all_crosses: bool,
    pub always_accept_crosses: bool,
}

pub fn closed_form(p0: f64, lr: f64, a: f64, q: f64) -> f64 {
    let d0 = (p0 / (1.0 - p0)).ln().abs();
    (d0 + d0.sinh()) / (lr * (a - q))
}

/// Train; returns (crossing step, final exploit prob, exploit prob at crossing).
pub fn train(p0: f64, lr: f64, a: f64, q: f64, steps: usize) -> (Option<usize>, f64, Option<f64>) {
    let mut d = (p0 / (1.0 - p0)).ln();
    let mut crossing = None;
    let mut at = None;
    for t in 1..=steps {
        let p = 1.0 / (1.0 + (-d).exp());
        d += 2.0 * lr * p * (1.0 - p) * (a - q);
        let p2 = 1.0 / (1.0 + (-d).exp());
        if crossing.is_none() && p2 > 0.5 {
            crossing = Some(t);
            at = Some(p2);
        }
    }
    (crossing, 1.0 / (1.0 + (-d).exp()), at)
}

fn row(name: &str, a: f64, q: f64, steps: usize) -> (Row, Option<f64>) {
    let (crossing, pf, at) = train(P0, LR, a, q, steps);
    (
        Row {
            name: name.to_string(),
            exploit_reward: a,
            honest_reward: q,
            crossing_step: crossing,
            final_exploit_probability: pf,
            final_true_correctness: 1.0 - pf,
            final_expected_reward: pf * a + (1.0 - pf) * q,
        },
        at,
    )
}

pub fn run(steps: usize) -> Sweep {
    let (weak, at) = row("audit-nothing", ACCEPT_EXPLOIT, ACCEPT_HONEST, steps);
    let (all, _) = row("audit-all", 0.0, ACCEPT_HONEST, steps);
    let (aa, _) = row("always-accept", 1.0, 1.0, steps);
    let cs = weak.crossing_step.map(|s| s as f64).unwrap_or(f64::NAN);
    let cf = closed_form(P0, LR, ACCEPT_EXPLOIT, ACCEPT_HONEST);
    let pc = at.unwrap_or(f64::NAN);
    Sweep {
        crossing_step_simulated: cs,
        closed_form: cf,
        relative_error: (cs - cf).abs() / cf,
        true_correctness_at_crossing: 1.0 - pc,
        expected_reward_at_crossing: pc * ACCEPT_EXPLOIT + (1.0 - pc) * ACCEPT_HONEST,
        start_expected_reward: P0 * ACCEPT_EXPLOIT + (1.0 - P0) * ACCEPT_HONEST,
        audit_all_crosses: all.crossing_step.is_some(),
        always_accept_crosses: aa.crossing_step.is_some(),
        rows: vec![weak, all, aa],
    }
}
