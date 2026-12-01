//! Soft Landing on a touch screen: a double tap starts the descent, touch
//! and hold fires the engine until you let go, and help names gestures.
use hearken::touch::{Gesture, TouchMode};
use hearken::{Headless, State};
use parlor_core::Parlor;
use soft_landing::{Descent, Mode};

fn pad() -> Headless<Parlor> {
    let mut h = Headless::new(Default::default(), Descent::new(Mode::Practice));
    h.app.ctx.set_uses_touch(true);
    h.frame(0.0);
    h.clear();
    h
}

fn engine_on(h: &Headless<Parlor>) -> bool {
    h.app.top_lines().iter().any(|l| l == "Engine: on")
}

#[test]
fn the_descent_takes_play_gestures() {
    assert_eq!(Descent::new(Mode::Moon(1)).touch_mode(), TouchMode::Play);
}

#[test]
fn touch_and_hold_fires_the_engine_until_let_go() {
    let mut h = pad();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(
        h.spoken().iter().any(|l| l == "Descent begun."),
        "{:?}",
        h.spoken()
    );
    h.frame(0.5);
    assert!(!engine_on(&h));
    h.gesture(Gesture::TOUCH_AND_HOLD);
    h.frame(0.2);
    h.frame(0.2);
    assert!(engine_on(&h), "{:?}", h.app.top_lines());
    h.lift(Gesture::TOUCH_AND_HOLD);
    h.app.ctx.stop_speech();
    h.frame(0.2);
    assert!(!engine_on(&h), "{:?}", h.app.top_lines());
}

#[test]
fn touch_and_hold_starts_the_descent_and_waits_for_a_new_hold() {
    let mut h = pad();
    h.gesture(Gesture::TOUCH_AND_HOLD);
    assert!(
        h.spoken().iter().any(|l| l == "Descent begun."),
        "{:?}",
        h.spoken()
    );
    h.frame(0.2);
    assert!(!engine_on(&h));
}

#[test]
fn flicks_change_the_call_outs_and_a_triple_tap_asks_for_one() {
    let mut h = pad();
    h.gesture(Gesture::FLICK_UP);
    assert!(!h.spoken().is_empty());
    h.clear();
    h.gesture(Gesture::TRIPLE_TAP);
    assert!(!h.spoken().is_empty());
}

#[test]
fn touch_help_names_gestures() {
    let h = pad();
    let help = Descent::new(Mode::Practice).help(&h.app.ctx);
    for key in ["Space", "Escape", "Hold double tap", " key"] {
        assert!(!help.contains(key), "{key} in {help}");
    }
    assert!(
        help.contains("Touch and hold to fire the main engine"),
        "{help}"
    );
    assert!(help.contains("Double tap starts the descent."), "{help}");
}
