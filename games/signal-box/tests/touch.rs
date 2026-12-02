//! Signal Box on a touch screen: the shared play gestures answer the
//! calls, and help names gestures instead of keys.
use hearken::touch::{Gesture, TouchMode};
use hearken::{Headless, State};
use parlor_core::Parlor;
use signal_box::rules;
use signal_box::{Mode, Signal};

fn practice() -> Headless<Parlor> {
    rules::fix_seed(Some(42));
    let mut h = Headless::new(Default::default(), Signal::with_seed(Mode::Practice, 42));
    h.app.ctx.set_uses_touch(true);
    h.frame(0.0);
    h.clear();
    h
}

fn said(h: &Headless<Parlor>) -> String {
    h.spoken().join(" ")
}

#[test]
fn the_shift_takes_play_gestures() {
    assert_eq!(Signal::new(Mode::Shift).touch_mode(), TouchMode::Play);
}

#[test]
fn a_flick_before_the_line_opens_plays_its_call() {
    let mut h = practice();
    h.gesture(Gesture::FLICK_RIGHT);
    assert!(
        said(&h).contains("Flick right throws the points right."),
        "{}",
        said(&h)
    );
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_RIGHT);
    let hint = said(&h);
    assert!(hint.contains("Ring back, double tap."), "{hint}");
}

#[test]
fn a_tap_reads_the_status() {
    let mut h = practice();
    h.gesture(Gesture::TAP);
    assert!(!h.spoken().is_empty());
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = practice();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_ne!(h.app.top_name(), signal_box::play::PLAY_NAME);
}

#[test]
fn touch_help_names_gestures() {
    let h = practice();
    let help = Signal::new(Mode::Practice).help(&h.app.ctx);
    for key in ["Space", "Escape", "arrow", " key"] {
        assert!(!help.contains(key), "{key} in {help}");
    }
    assert!(help.contains("Double tap opens the line."), "{help}");
    assert!(
        help.contains("Flick down with two fingers to pause."),
        "{help}"
    );
}
