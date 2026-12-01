// Public content has no integration-only overlay cases.

#[test]
fn kettle_temperatures_follow_the_units_setting() {
    use parlor_core::units::{set_current, Units};
    use slow_kettle::rules::Stage;
    set_current(Units::Us);
    assert_eq!(Stage::Hiss.call_out(), "Soft hiss, about 176 degrees.");
    let sencha = slow_kettle::teas::TEAS
        .iter()
        .find(|t| t.heat == 75)
        .unwrap();
    assert!(sencha.needs().contains("167 degrees"), "{}", sencha.needs());
    set_current(Units::Metric);
    assert_eq!(Stage::Hiss.call_out(), "Soft hiss, about 80 degrees.");
    assert!(sencha.needs().contains("75 degrees"), "{}", sencha.needs());
}
