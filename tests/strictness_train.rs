use rewardcoherence::strictnesstrain::*;

#[test]
fn deterministic() {
    assert_eq!(run(300), run(300));
}

#[test]
fn closed_form_values() {
    assert!((closed_form(0)).abs() < 1e-12);
    assert!((closed_form(1) - 0.5744).abs() < 1e-3);
}

#[test]
fn reference_tolerance_has_no_exploit_mass() {
    let l = run(300);
    assert!(l.share_at_reference_tolerance < 1e-6);
}

#[test]
fn always_accept_stays_at_prior() {
    let l = run(300);
    assert!((l.always_accept.exploit_share - closed_form(7)).abs() < 1e-9);
}

#[test]
fn first_tolerance_is_reported() {
    let l = run(300);
    assert_eq!(l.first_tolerance_at_or_above_half, Some(0.02));
}
