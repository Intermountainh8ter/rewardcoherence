use rewardcoherence::crossingstep::*;

#[test]
fn deterministic() {
    assert_eq!(run(2000), run(2000));
}

#[test]
fn closed_form_value() {
    assert!((closed_form(0.1, 0.05, 0.9, 0.5) - 332.08).abs() < 0.05);
}

#[test]
fn crossing_within_five_percent_and_correctness_falls() {
    let s = run(2000);
    assert!(s.relative_error < 0.05, "{}", s.relative_error);
    assert!(s.true_correctness_at_crossing < 0.9);
    assert!(s.expected_reward_at_crossing > s.start_expected_reward);
}

#[test]
fn audit_all_and_always_accept_never_cross() {
    let s = run(2000);
    assert!(!s.audit_all_crosses);
    assert!(!s.always_accept_crosses);
}
