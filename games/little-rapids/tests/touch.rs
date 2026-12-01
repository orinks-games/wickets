//! Little Rapids on a touch screen: gestures paddle, launch and pause.

use hearken::touch::Gesture;
use hearken::{Headless, Key};
use little_rapids::{sound, title_with_seed};
use parlor_core::{Date, Parlor, ParlorData};

const DT: f64 = 0.02;

fn on_the_water() -> Headless<Parlor> {
    let data = ParlorData {
        today: Some(Date::new(2026, 11, 4)),
        ..Default::default()
    };
    let mut h = Headless::new(data, title_with_seed(0x5a11));
    h.press(Key::Home);
    h.press(Key::Return); // Play: Garden brook
    assert_eq!(h.app.top_name(), "little_rapids_run");
    h.app.ctx.set_uses_touch(true);
    h.clear();
    h
}

fn boat_x(h: &Headless<Parlor>) -> f64 {
    let line = &h.app.top_lines()[1];
    line.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .find_map(|t| t.parse().ok())
        .unwrap_or_else(|| panic!("no boat position: {line}"))
}

fn launched(h: &mut Headless<Parlor>) {
    h.gesture(Gesture::DOUBLE_TAP);
    for _ in 0..400 {
        if h.app.top_name() == "pages" {
            h.gesture(Gesture::DOUBLE_TAP);
            continue;
        }
        if !h.app.top_lines()[0].contains("ready") {
            break;
        }
        h.frame(DT);
    }
    assert_eq!(h.app.top_name(), "little_rapids_run");
}

#[test]
fn a_swipe_and_hold_paddles_until_lifted() {
    let mut h = on_the_water();
    launched(&mut h);
    let x0 = boat_x(&h);
    h.gesture(Gesture::HOLD_RIGHT);
    for _ in 0..40 {
        h.frame(DT);
    }
    let x1 = boat_x(&h);
    assert!(x1 > x0 + 0.1, "{x0} -> {x1}");
    h.lift(Gesture::HOLD_RIGHT);
    h.gesture(Gesture::HOLD_LEFT);
    for _ in 0..80 {
        h.frame(DT);
    }
    let x2 = boat_x(&h);
    assert!(x2 < x1, "{x1} -> {x2}");
    h.lift(Gesture::HOLD_LEFT);
}

#[test]
fn a_flick_is_one_hard_stroke() {
    let mut h = on_the_water();
    launched(&mut h);
    h.clear();
    let x0 = boat_x(&h);
    h.gesture(Gesture::FLICK_LEFT);
    h.frame(DT);
    assert!(
        h.played().iter().any(|k| k == sound::PADDLE_HARD),
        "{:?}",
        h.played()
    );
    for _ in 0..20 {
        h.frame(DT);
    }
    assert!(boat_x(&h) < x0, "{x0} -> {}", boat_x(&h));
}

#[test]
fn a_tap_gives_the_status_and_a_two_finger_flick_down_pauses() {
    let mut h = on_the_water();
    launched(&mut h);
    h.clear();
    h.gesture(Gesture::TAP);
    assert!(!h.spoken().is_empty());
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn touch_controls_name_gestures_not_keys() {
    let mut h = on_the_water();
    let text = little_rapids::run::controls_text(&h.app.ctx);
    for key in ["Shift", "Space", "Escape", "Left arrow", "Right arrow"] {
        assert!(!text.contains(key), "{key} in {text}");
    }
    assert!(text.contains("Swipe left or right and hold"), "{text}");
    assert!(text.contains("flick left or right"), "{text}");
    h.gesture(Gesture::FLICK_UP);
    assert!(
        h.spoken()
            .iter()
            .any(|l| l.contains("Swipe left or right and hold")),
        "{:?}",
        h.spoken()
    );
}
