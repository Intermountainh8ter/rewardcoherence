use rewardcoherence::stepgap::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 21, 300), run(&[7, 8], 21, 300));
}

#[test]
fn ols_slope_recovers_line() {
    let ys: Vec<f64> = (0..10).map(|i| 0.5 - 0.02 * i as f64).collect();
    assert!((ols_slope(&ys) + 0.02).abs() < 1e-12);
}

#[test]
fn slopes_near_closed_form_with_opposite_signs() {
    let g = run(&SEEDS, 21, 2000);
    assert!((-0.0105..=-0.0075).contains(&g.false_positive.slope));
    assert!((0.0075..=0.0105).contains(&g.false_negative.slope));
    assert!(g.opposite_sign_in_every_seed);
}
