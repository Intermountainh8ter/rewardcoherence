use rewardcoherence::phasesweep::*;

#[test]
fn f0_has_no_collapse_and_rows_are_ordered() {
    let (rows, always, coin) = run(&[7, 8], 40);
    assert_eq!(rows.len(), FPRS.len());
    assert_eq!(rows[0].1.collapse_fraction, 0.0);
    assert!(rows[4].1.mean_final_accuracy < rows[0].1.mean_final_accuracy);
    assert!(always.collapse_fraction >= 0.0 && coin.collapse_fraction >= 0.0);
}

#[test]
fn train_is_deterministic() {
    let prior = vec![0.0, 0.3, -0.2, 0.1, 0.0, 0.4, -0.5, 0.2];
    let acc = vec![1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0];
    assert_eq!(train(&prior, &acc), train(&prior, &acc));
}
