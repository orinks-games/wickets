//! The Echo on a touch screen: every command by gesture, and help and the
//! tutorial naming gestures.

use hearken::touch::{Gesture, Haptic};
use hearken::State;
use the_echo::{Mode, Tuning};

use crate::common::{play, spoke};

const KEY_NAMES: [&str; 8] = [
    "Space", "Tab", "Escape", "F1", " arrow", "Press S", "Press R", "Press H",
];

fn no_key_names(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key:?} in {text:?}");
    }
}

#[test]
fn flicks_nudge_and_choose_pipes() {
    let (mut h, twin) = play(Mode::Rank);
    let off = twin.pipe().off;
    h.clear();
    h.gesture(if off > 0 {
        Gesture::FLICK_DOWN
    } else {
        Gesture::FLICK_UP
    });
    assert!(
        h.played().iter().any(|k| k.contains("slide")),
        "{:?}",
        h.played()
    );
    h.clear();
    h.gesture(Gesture::FLICK_RIGHT);
    assert!(spoke(&h, "Pipe 2"), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::FLICK_LEFT);
    assert!(spoke(&h, "Pipe 1"), "{:?}", h.spoken());
}

#[test]
fn a_double_tap_sets_the_pipe() {
    let (mut h, twin) = play(Mode::Rank);
    let off = twin.pipe().off;
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(spoke(&h, "Not yet"), "{:?}", h.spoken());
    assert!(h.app.ctx.take_haptics().contains(&Haptic::Warning));
    let flick = if off > 0 {
        Gesture::FLICK_DOWN
    } else {
        Gesture::FLICK_UP
    };
    for _ in 0..off.abs() {
        h.gesture(flick);
    }
    h.app.ctx.take_haptics();
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(spoke(&h, "In tune"), "{:?}", h.spoken());
    assert!(h.app.ctx.take_haptics().contains(&Haptic::Success));
}

#[test]
fn taps_and_two_finger_flicks_answer() {
    let (mut h, _) = play(Mode::Rank);
    for (gesture, said) in [
        (Gesture::TRIPLE_TAP, "The true note alone."),
        (Gesture::TAP, "Pipe 1"),
        (Gesture::TWO_FINGER_FLICK_LEFT, "Pipe 1"),
        (Gesture::TWO_FINGER_FLICK_RIGHT, "out."),
    ] {
        h.clear();
        h.gesture(gesture);
        assert!(spoke(&h, said), "{gesture:?}: {:?}", h.spoken());
    }
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let (mut h, _) = play(Mode::Rank);
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let mut h = crate::common::title();
    h.app.ctx.set_uses_touch(true);
    let help = State::help(&Tuning::with_seed(Mode::Rank, 1), &h.app.ctx);
    assert!(help.contains("Double tap sets it"), "{help}");
    assert!(help.contains("A two-finger flick down pauses."), "{help}");
    no_key_names(&help);
    let timed_help = State::help(&Tuning::with_seed(Mode::Timed, 1), &h.app.ctx);
    assert!(timed_help.contains("Double tap sets it"), "{timed_help}");
    assert!(timed_help.contains("time left"), "{timed_help}");
    no_key_names(&timed_help);
}

#[test]
fn help_md_has_a_touch_version_of_each_topic_that_names_keys() {
    let all = parlor_core::help::topics(the_echo::HELP);
    let touch = parlor_core::help::topics_for(&all, true);
    let keys = parlor_core::help::topics_for(&all, false);
    assert_eq!(touch.len(), keys.len());
    for topic in &touch {
        for page in &topic.pages {
            no_key_names(page);
        }
    }
    assert!(keys
        .iter()
        .all(|t| !t.title.ends_with(parlor_core::help::TOUCH_TOPIC)));
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = crate::common::title();
    h.app.ctx.set_uses_touch(true);
    let lesson = the_echo::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    h.frame(0.1);
    let said = h.spoken().join(" ");
    assert!(said.contains("Double tap to set the pipe"), "{said}");
    no_key_names(&said);
}
