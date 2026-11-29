use rewardcoherence::zeroadv::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 500), run(&[7, 8], 500));
}

#[test]
fn closed_forms_match_hand_values() {
    assert!((closed_form_zero_adv(0.05, 8) - 0.1113).abs() < 0.001);
    assert!((closed_form_hack_share(0.05) - 0.1667).abs() < 0.001);
    assert_eq!(closed_form_hack_share(0.0), 0.0);
}

#[test]
fn simulation_tracks_closed_forms() {
    let s = run(&SEEDS, 20000);
    assert!((s.zero_advantage_share_f005_g8 - 0.1113).abs() < 0.01);
    assert!(s.strict_minus_lenient_g8 >= 0.10);
    assert!((s.hack_share_f005 - 0.1667).abs() < 0.01);
}
