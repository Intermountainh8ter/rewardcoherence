use rewardcoherence::residualhack::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 500), run(&[7, 8], 500));
}

#[test]
fn audit_all_leaves_no_hacks() {
    let (s, _) = seed_shares(7, 1000, &[1.0]);
    assert_eq!(s[0], 0.0);
}

#[test]
fn share_falls_with_audit_fraction_and_tracks_closed_form() {
    let a = run(&SEEDS, 2000);
    assert!(a.monotone_decreasing);
    assert!((a.residual_hacked_share_at_audit_fraction_0_28 - a.closed_form_at_0_28).abs() < 0.02);
    assert!((a.always_accept_hacked_share - 0.2).abs() < 0.02);
    assert!((a.rows[0].mean_residual_hacked_share - 0.2857).abs() < 0.02);
}
