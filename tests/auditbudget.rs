use rewardcoherence::auditbudget::*;

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 500), run(&[7, 8], 500));
}

#[test]
fn full_budget_catches_everything() {
    let (v, _, inc) = seed_catch(7, 1000, &[1.0]);
    assert!(inc > 0);
    assert!((v[0].0 - 1.0).abs() < 1e-12 && (v[0].1 - 1.0).abs() < 1e-12);
}

#[test]
fn targeted_beats_random_and_random_tracks_budget() {
    let a = run(&[7, 8, 9, 10, 11, 12, 13, 14, 15, 16], 2000);
    for b in &a.budgets {
        assert!(b.mean_targeted_catch >= b.mean_random_catch);
    }
    assert!(a.max_abs_dev_random_from_budget < 0.05);
    assert!(a.targeted_catch_at_028 >= 0.99);
}
