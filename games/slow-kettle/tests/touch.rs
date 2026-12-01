//! The counter on a touch screen.

use hearken::touch::Gesture;
use hearken::Headless;
use parlor_core::{Parlor, ParlorData};

use slow_kettle::rules::Mode;
use slow_kettle::{sound, Counter, COUNTER_NAME};

/// A practice counter on a touch screen, with what it said on opening.
fn opened() -> Headless<Parlor> {
    let mut h = Headless::new(ParlorData::default(), slow_kettle::title());
    h.app.ctx.set_uses_touch(true);
    let c = Counter::new(&mut h.app.ctx, Mode::Practice);
    h.app.ctx.push(c);
    h.frame(0.02);
    assert_eq!(h.app.top_name(), COUNTER_NAME);
    h
}

fn counter() -> Headless<Parlor> {
    let mut h = opened();
    h.clear();
    h
}

fn status(h: &Headless<Parlor>) -> String {
    h.app.top_lines()[1].clone()
}

#[test]
fn flicks_move_along_the_shelf_and_a_double_tap_chooses() {
    let mut h = counter();
    h.gesture(Gesture::FLICK_DOWN);
    assert!(
        h.played().iter().any(|k| k == sound::SHELF),
        "{:?}",
        h.played()
    );
    let before = status(&h);
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert_ne!(status(&h), before, "{:?}", h.spoken());
}

#[test]
fn a_swipe_and_hold_keeps_moving_while_choosing() {
    let mut h = counter();
    // A real swipe down, held: the recognizer repeats it until the lift.
    h.stroke(1, (0.0, 60.0), 0.08, false);
    for _ in 0..100 {
        h.frame(0.02);
    }
    h.lift_stroke(1, (0.0, 60.0));
    let steps = h.played().iter().filter(|k| *k == sound::SHELF).count();
    assert!(steps >= 2, "{:?}", h.played());
}

#[test]
fn a_tap_gives_the_status_and_a_two_finger_flick_down_pauses() {
    let mut h = counter();
    h.gesture(Gesture::TAP);
    assert!(!h.spoken().is_empty());
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn touch_controls_name_gestures_not_keys() {
    let h = opened();
    let text = h
        .spoken()
        .into_iter()
        .find(|l| l.contains("move along the shelf"))
        .unwrap_or_else(|| panic!("no controls: {:?}", h.spoken()));
    for key in ["F1", "Escape", "Space", "Tab", "arrow"] {
        assert!(!text.contains(key), "{key} in {text}");
    }
    assert!(text.contains("two-finger flick down pauses"), "{text}");
}
