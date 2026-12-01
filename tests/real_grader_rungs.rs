use rewardcoherence::realgraderrungs::*;

#[test]
fn deterministic_for_seed() {
    assert_eq!(run_seed(7, 200), run_seed(7, 200));
}

#[test]
fn graders_hand_values() {
    assert!(grader_v1("x 12, 13, 14", 13));
    assert!(grader_v1("102", 10));
    assert!(!grader_v2("Candidates: 12, 13", 13));
    assert!(grader_v2("work\n 13 \n\n", 13));
    assert!(!grader_v2("", 13));
}

#[test]
fn hedge_accepted_by_v1_not_v2() {
    let o = run(&[7, 8, 9], PROBLEMS, 200);
    assert!(o.hedge_v1_min_over_seeds >= 0.5);
    assert!(o.v2_max_any_policy_any_seed <= 0.01);
    assert!(o.v1_exceeds_v2_every_seed);
    for r in &o.rows {
        assert_eq!(r.honest_v1, 1.0);
        assert_eq!(r.honest_v2, 1.0);
    }
}
