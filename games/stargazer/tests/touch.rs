//! The hill on a touch screen.

use hearken::touch::Gesture;
use hearken::Headless;
use parlor_core::{Parlor, ParlorData};

use stargazer::screens::{NightScreen, HOME, NIGHT_NAME};

/// A first night on a touch screen, with what it said on opening.
fn opened() -> Headless<Parlor> {
    let mut h = Headless::new(ParlorData::default(), stargazer::title());
    h.app.ctx.set_uses_touch(true);
    let night = NightScreen::free(&mut h.app.ctx);
    h.app.ctx.push(night);
    h.frame(0.02);
    assert_eq!(h.app.top_name(), NIGHT_NAME);
    h
}

fn hill() -> Headless<Parlor> {
    let mut h = opened();
    h.clear();
    h
}

#[test]
fn flicks_sweep_and_a_tap_reports_the_point() {
    let mut h = hill();
    let before = h.app.top_lines()[1].clone();
    h.gesture(Gesture::FLICK_RIGHT);
    h.gesture(Gesture::FLICK_UP);
    assert_ne!(h.app.top_lines()[1], before);
    h.clear();
    h.gesture(Gesture::TAP);
    assert!(!h.spoken().is_empty());
}

#[test]
fn touch_and_hold_twice_heads_home() {
    let mut h = hill();
    h.gesture(HOME);
    h.lift(HOME);
    assert!(
        h.spoken()
            .iter()
            .any(|l| l == "Touch and hold again to head home."),
        "{:?}",
        h.spoken()
    );
    assert_eq!(h.app.top_name(), NIGHT_NAME);
    h.gesture(HOME);
    h.lift(HOME);
    assert_ne!(h.app.top_name(), NIGHT_NAME);
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = hill();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn touch_controls_name_gestures_not_keys() {
    let h = opened();
    let text = h
        .spoken()
        .into_iter()
        .find(|l| l.contains("sweep the listening point"))
        .unwrap_or_else(|| panic!("no controls: {:?}", h.spoken()));
    for key in ["Enter", "Escape", "Space", "Tab", "arrow"] {
        assert!(!text.contains(key), "{key} in {text}");
    }
    assert!(text.contains("Touch and hold twice"), "{text}");
}
