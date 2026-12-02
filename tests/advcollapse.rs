use rewardcoherence::advcollapse::*;

#[test]
fn enumerates_165_groups_of_8() {
    assert_eq!(groups(8).len(), 165);
    assert_eq!(run(8).pairs, 165 * 164 / 2);
}

#[test]
fn swapping_format_only_and_correct_only_collides_under_summed() {
    let a = [2, 3, 1, 2];
    let b = [2, 1, 3, 2];
    assert_eq!(summed_key(&a), summed_key(&b));
}

#[test]
fn small_case_hand_count() {
    // n=1: groups 00,01,10,11 all have zero advantage under both schemes.
    let c = run(1);
    assert_eq!(c.groups, 4);
    assert_eq!(c.identical_pairs_summed, 6);
    assert_eq!(c.identical_pairs_per_component, 6);
}

#[test]
fn hashed_and_direct_counts_agree() {
    assert!(run(8).direct_count_matches);
    assert_eq!(run(8), run(8));
}
