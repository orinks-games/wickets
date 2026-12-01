//! The hall on a touch screen: every command by gesture, and help and the
//! tutorial naming gestures.

use hearken::touch::{Gesture, Haptic};
use lamplighter::play::PLAY_NAME;
use lamplighter::rules::Side;
use lamplighter::{Mode, Round};
use parlor_core::help::{topics, topics_for};

use crate::common::{play, spoke, title};

const KEY_NAMES: [&str; 7] = [
    "Space",
    "Escape",
    "F1",
    "Up arrow",
    "Left arrow",
    "press S",
    "Press S",
];

fn no_keys(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key} in {text:?}");
    }
}

#[test]
fn a_double_tap_lights_the_taper_and_flicks_walk() {
    let (mut h, _) = play(Mode::Round);
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(spoke(&h, "Taper lit."), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::FLICK_UP);
    assert!(spoke(&h, "2."), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::FLICK_DOWN);
    assert!(spoke(&h, "1."), "{:?}", h.spoken());
}

#[test]
fn flicks_reach_and_light_a_lamp() {
    let (mut h, mut twin) = play(Mode::Practice);
    let (ahead, side) = twin.nearest_out().unwrap();
    let walk = if ahead > 0 {
        Gesture::FLICK_UP
    } else {
        Gesture::FLICK_DOWN
    };
    for _ in 0..ahead.abs() {
        h.gesture(walk);
        twin.walk(ahead > 0);
    }
    h.clear();
    h.app.ctx.take_haptics();
    h.gesture(match side {
        Side::Left => Gesture::FLICK_LEFT,
        Side::Right => Gesture::FLICK_RIGHT,
    });
    assert!(spoke(&h, "Lit."), "{:?}", h.spoken());
    assert!(h.app.ctx.take_haptics().contains(&Haptic::Success));
}

#[test]
fn a_flick_through_the_recognizer_walks() {
    let (mut h, _) = play(Mode::Practice);
    h.clear();
    h.stroke(1, (0.0, -60.0), 0.08, true);
    assert!(spoke(&h, "2."), "{:?}", h.spoken());
}

#[test]
fn tap_and_two_finger_flicks_report() {
    let (mut h, _) = play(Mode::Practice);
    h.clear();
    h.gesture(Gesture::TAP);
    assert!(spoke(&h, "at step 1"), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_LEFT);
    assert!(spoke(&h, "Step 1 of"), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_RIGHT);
    assert!(spoke(&h, "Nearest lamp out"), "{:?}", h.spoken());
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let (mut h, _) = play(Mode::Practice);
    assert_eq!(h.app.top_name(), PLAY_NAME);
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_ne!(h.app.top_name(), PLAY_NAME);
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    h.app.ctx.push(Round::with_seed(Mode::Round, 1));
    h.frame(0.0);
    let round = Round::with_seed(Mode::Round, 1);
    let controls = round.controls(&h.app.ctx);
    assert!(controls.contains("Flick up"), "{controls}");
    assert!(
        controls.contains("two-finger flick down pauses"),
        "{controls}"
    );
    no_keys(&controls);
    for line in h.spoken() {
        no_keys(&line);
    }
    let help = topics_for(&topics(lamplighter::HELP), true);
    for t in &help {
        no_keys(&t.pages.join(" "));
    }
    assert!(help.iter().any(|t| t.title == "Controls"));
}

#[test]
fn the_tutorial_names_gestures_on_a_touch_screen() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    let lesson = lamplighter::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    let said = h.spoken().join(" ");
    no_keys(&said);
    assert!(
        said.contains("Flick up walks toward the far wall"),
        "{said}"
    );
}

#[test]
fn a_swipe_up_and_hold_keeps_walking() {
    let (mut h, _) = play(Mode::Practice);
    h.clear();
    h.stroke(1, (0.0, -60.0), 0.3, false);
    crate::common::wait(&mut h, 2.0);
    h.lift_stroke(1, (0.0, -60.0));
    assert!(spoke(&h, "3."), "{:?}", h.spoken());
}
