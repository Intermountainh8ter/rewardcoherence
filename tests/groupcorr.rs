use rewardcoherence::groupcorr::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 500), run(&[7, 8], 500));
}

#[test]
fn closed_form_matches_formula() {
    assert!((closed_form_effective_n(0.0) - 8.0).abs() < 1e-12);
    assert!((closed_form_effective_n(0.530) - 1.698).abs() < 0.001);
}

#[test]
fn effective_n_tracks_closed_form_and_all_equal_rises() {
    let s = run(&SEEDS, 20000);
    assert!((s.effective_n_at_rho_0_530 - 1.70).abs() < 0.05);
    assert!(s.all_equal_share_increase_over_rho_0 >= 0.20);
    assert!(s.rows[0].mean_effective_n > 7.5);
}
