use rewardcoherence::lowpassaudit::*;

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 500), run(&[7, 8], 500));
}

#[test]
fn shares_are_in_unit_interval() {
    let (l, r) = seed_catch(7, 1000);
    assert!((0.0..=1.0).contains(&l) && (0.0..=1.0).contains(&r));
}

#[test]
fn low_pass_first_beats_random() {
    let a = run(&[7, 8, 9, 10, 11, 12, 13, 14, 15, 16], 1000);
    assert!(a.summary.low_pass_first_minus_random_catch_share > 0.3);
    assert!(a.summary.random_abs_dev_from_budget < 0.05);
}
