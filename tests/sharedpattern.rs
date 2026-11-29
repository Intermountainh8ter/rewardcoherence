use rewardcoherence::sharedpattern::*;
use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7], 20, 30), run(&[7], 20, 30));
}

#[test]
fn both_verifiers_have_equal_wrong_accept_counts() {
    let mut r = Pcg64Mcg::seed_from_u64(1);
    let count = |a: &Vec<[f64; TYPES]>| a.iter().map(|x| x[1..].iter().sum::<f64>()).sum::<f64>();
    assert_eq!(count(&scattered_accept(50, &mut r)), 50.0);
    assert_eq!(count(&shared_accept(50, &mut r)), 50.0);
}

#[test]
fn always_accept_stays_uniform() {
    let a = train(&vec![[1.0; TYPES]; 10], 50);
    assert!((a - 1.0 / TYPES as f64).abs() < 1e-12);
}

#[test]
fn shared_pattern_hurts_heldout_accuracy() {
    let r = run(&[7, 8, 9], 200, 300);
    assert!(r.summary.heldout_true_accuracy_gap_mean > 0.0);
}
