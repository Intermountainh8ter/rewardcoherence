use rewardcoherence::audittrain::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 50), run(&[7, 8], 50));
}

#[test]
fn always_accept_keeps_policy_near_uniform() {
    let (_, aa) = seed_accuracy(7, 300, &[0.0]);
    assert!((aa - 0.125).abs() < 0.05);
}

#[test]
fn audit_all_beats_always_accept_and_is_monotone() {
    let a = run(&SEEDS, 300);
    assert!(a.monotone_in_every_seed);
    assert!(a.always_accept_correctness_gap >= 0.6);
    assert!((a.accuracy_at_audit_fraction_0_0 - 0.5).abs() < 0.15);
}
