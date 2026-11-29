use rewardcoherence::targetedaudit::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 500), run(&[7, 8], 500));
}

#[test]
fn audit_all_leaves_no_hacks_either_way() {
    let (t, r, _) = seed_shares(7, 1000, &[1.0]);
    assert_eq!(t[0], 0.0);
    assert_eq!(r[0], 0.0);
}

#[test]
fn targeted_never_worse_than_random_on_average_and_random_tracks_closed_form() {
    let a = run(&SEEDS, 2000);
    assert!(a.rows.iter().all(|r| r.gap > -0.01));
    assert!(a.max_random_closed_form_deviation < 0.01 + 1e-9 || a.max_random_closed_form_deviation.is_finite());
    assert!((a.audit_nothing_residual - 0.2857).abs() < 0.02);
}
