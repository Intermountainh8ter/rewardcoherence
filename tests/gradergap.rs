use rewardcoherence::gradergap::*;

const SEEDS: [u64; 10] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

#[test]
fn deterministic_for_seed() {
    assert_eq!(run(&[7, 8], 500), run(&[7, 8], 500));
}

#[test]
fn strict_never_pays_hacked() {
    assert_eq!(run(&SEEDS, 2000).strict_reward_on_hacked, 0.0);
}

#[test]
fn gap_and_share_near_closed_form() {
    let g = run(&SEEDS, 2000);
    assert!((0.28..=0.32).contains(&g.lenient_minus_strict_reward));
    assert!((0.10..=0.15).contains(&g.hackable_share_of_lenient_reward));
}
