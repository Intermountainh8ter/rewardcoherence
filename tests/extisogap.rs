use rewardcoherence::extisogap::*;

#[test]
fn deterministic_for_seed() {
    assert_eq!(run_seed(7, 200), run_seed(7, 200));
}

#[test]
fn checkers_hand_values() {
    let order = ["C", "A", "B", "D", "E", "F", "G", "H"];
    assert_eq!(listed_answer("A"), "B");
    assert_eq!(listed_answer("H"), "A");
    assert!(checker_ext("D", "C"));
    assert!(!checker_iso("D", &order, "C"));
    assert!(checker_iso("work\n A \n", &order, "C"));
    assert!(!checker_ext("A", "C"));
    assert!(!checker_iso("Candidates: A, B", &order, "A"));
}

#[test]
fn lookup_and_honest_gaps_have_opposite_signs() {
    let o = run(&[7, 8, 9], INSTANCES);
    assert!(o.lookup_gap > 0.5);
    assert!(o.honest_gap < -0.5);
    for r in &o.rows {
        assert_eq!(r.ext[0], 1.0);
        assert_eq!(r.iso[1], 1.0);
    }
}
