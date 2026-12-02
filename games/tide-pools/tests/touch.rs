//! Tide Pools on a touch screen: every command by gesture, and help and
//! the tutorial naming gestures.

use hearken::touch::Gesture;
use hearken::{Headless, Key, State};
use parlor_core::Parlor;
use tide_pools::outing::{outing_for, OutingScreen};
use tide_pools::rules::Mode;

use crate::common::{choose, spoke, title};

const KEY_NAMES: [&str; 8] = [
    "Space", "Tab", "Escape", "F1", " arrow", "Press S", "Press R", "Press H",
];

fn no_key_names(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key:?} in {text:?}");
    }
}

/// The practice pools on a touch screen.
fn pools() -> Headless<Parlor> {
    let mut h = title();
    choose(&mut h, "Practice pools");
    h.press(Key::Return);
    assert_eq!(h.app.top_name(), "tide_pools_outing");
    h.app.ctx.set_uses_touch(true);
    h
}

#[test]
fn flicks_walk_and_lean() {
    let mut h = pools();
    for (gesture, said) in [
        (Gesture::FLICK_UP, "Leaning in close"),
        (Gesture::FLICK_DOWN, "At the water's edge"),
        (Gesture::FLICK_RIGHT, "Pool 2"),
        (Gesture::FLICK_LEFT, "Pool 1"),
    ] {
        h.clear();
        h.gesture(gesture);
        assert!(spoke(&h, said), "{gesture:?}: {:?}", h.spoken());
    }
}

#[test]
fn a_double_tap_reaches_in_and_names_the_gesture() {
    let mut h = pools();
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(
        spoke(&h, "Out of reach. Flick up to lean in."),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn taps_and_two_finger_flicks_answer() {
    let mut h = pools();
    for (gesture, said) in [
        (Gesture::TRIPLE_TAP, "Nothing has called here yet."),
        (Gesture::TAP, "Pool 1"),
        (Gesture::TWO_FINGER_FLICK_LEFT, "Pool 1"),
        (Gesture::TWO_FINGER_FLICK_RIGHT, "Flick up to lean in."),
    ] {
        h.clear();
        h.gesture(gesture);
        assert!(spoke(&h, said), "{gesture:?}: {:?}", h.spoken());
    }
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = pools();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = pools();
    let screen = OutingScreen::new(outing_for(Mode::Practice), None);
    let help = State::help(&screen, &h.app.ctx);
    assert!(help.contains("double tap reaches in"), "{help}");
    assert!(help.contains("a two-finger flick down pauses"), "{help}");
    no_key_names(&help);
    let tank = tide_pools::menus::AquariumScreen::new();
    let help = State::help(&tank, &h.app.ctx);
    assert!(help.contains("two-finger flick down goes back"), "{help}");
    no_key_names(&help);
}

#[test]
fn a_two_finger_flick_down_leaves_the_aquarium() {
    let mut h = title();
    let name = h.app.top_name();
    h.app.ctx.push(tide_pools::menus::AquariumScreen::new());
    h.frame(0.0);
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), name);
}

#[test]
fn help_md_has_a_touch_version_of_each_topic_that_names_keys() {
    let all = parlor_core::help::topics(tide_pools::HELP);
    let touch = parlor_core::help::topics_for(&all, true);
    let keys = parlor_core::help::topics_for(&all, false);
    assert_eq!(touch.len(), keys.len());
    for topic in &touch {
        for page in &topic.pages {
            no_key_names(page);
        }
    }
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    let lesson = tide_pools::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    h.frame(0.1);
    let said = h.spoken().join(" ");
    assert!(said.contains("Flick up leans in close"), "{said}");
    no_key_names(&said);
}
