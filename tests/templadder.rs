use rewardcoherence::templadder::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 100), run(&[7, 8], 100));
}

#[test]
fn closed_form_matches_hand_value() {
    assert!((closed_form(0.3, 1.0) - 0.69).abs() < 0.01);
    assert!((closed_form(0.3, 0.3) - closed_form(0.3, 0.3)).abs() < 1e-12);
}

#[test]
fn simulation_tracks_closed_form_and_floor() {
    let l = run(&SEEDS, 400);
    assert!(l.abs_deviation_03_vs_10 < 0.02);
    assert!(l.nonincreasing);
    assert!(l.max_abs_shuffled_floor_tau < 0.05);
}
