//! The hamlet on a touch screen: every command by gesture, and help
//! naming gestures.

use hearken::touch::Gesture;
use hearken::{Headless, Key};
use larkfield::screen::{controls_text, JOBS, LIST, PEOPLE, TALK};
use larkfield::title_with_seed;
use parlor_core::help::{topics, topics_for};
use parlor_core::{Date, Parlor, ParlorData};

const KEY_NAMES: [&str; 8] = [
    "Space", "Escape", "F1", "Tab", "Enter", "Press J", "Press P", "Press S",
];

fn hamlet() -> Headless<Parlor> {
    let data = ParlorData {
        today: Some(Date::new(2026, 11, 4)),
        ..Default::default()
    };
    let mut h = Headless::new(data, title_with_seed(0x1a4c));
    h.press(Key::Home);
    h.gesture(Gesture::DOUBLE_TAP);
    for _ in 0..20 {
        if h.app.top_name() != "pages" {
            break;
        }
        h.gesture(Gesture::DOUBLE_TAP);
    }
    assert_eq!(h.app.top_name(), "larkfield_hamlet");
    h.clear();
    h
}

fn spoke(h: &Headless<Parlor>, needle: &str) -> bool {
    h.spoken().iter().any(|l| l.contains(needle))
}

fn no_keys(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key} in {text:?}");
    }
}

#[test]
fn flicks_walk_into_the_fields_and_a_double_tap_works_a_plot() {
    let mut h = hamlet();
    h.gesture(Gesture::FLICK_RIGHT);
    h.gesture(Gesture::FLICK_RIGHT);
    assert!(spoke(&h, "The fields"), "{:?}", h.spoken());
    h.gesture(Gesture::FLICK_UP);
    assert!(spoke(&h, "Row 1, plot 1: dug"), "{:?}", h.spoken());
    h.gesture(Gesture::DOUBLE_TAP);
    assert_ne!(h.app.top_name(), "larkfield_hamlet");
}

#[test]
fn three_finger_gestures_open_the_board_list_and_people() {
    let mut h = hamlet();
    h.gesture(JOBS);
    assert_eq!(h.app.top_name(), "larkfield_jobs");
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "larkfield_hamlet");
    h.clear();
    h.gesture(LIST);
    assert!(!h.spoken().is_empty());
    h.gesture(PEOPLE);
    assert_eq!(h.app.top_name(), "pages");
}

#[test]
fn touch_and_hold_talks() {
    let mut h = hamlet();
    h.gesture(Gesture::FLICK_LEFT);
    h.clear();
    h.gesture(TALK);
    h.lift(TALK);
    assert!(!h.spoken().is_empty());
}

#[test]
fn taps_and_two_finger_flicks_report() {
    let mut h = hamlet();
    for g in [
        Gesture::TAP,
        Gesture::TWO_FINGER_FLICK_LEFT,
        Gesture::TWO_FINGER_FLICK_RIGHT,
    ] {
        h.clear();
        h.gesture(g);
        assert!(!h.spoken().is_empty(), "{g:?} said nothing");
        no_keys(&h.spoken().join(" "));
    }
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = hamlet();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_ne!(h.app.top_name(), "larkfield_hamlet");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = hamlet();
    let text = controls_text(&h.app.ctx);
    assert!(text.contains("Touch and hold talks"), "{text}");
    assert!(text.contains("three-finger flick up"), "{text}");
    no_keys(&text);
    let help = topics_for(&topics(larkfield::HELP), true);
    assert!(help.iter().any(|t| t.title == "Controls"));
    for t in help
        .iter()
        .filter(|t| t.title == "Controls" || t.title == "Settlers")
    {
        no_keys(&t.pages.join(" "));
    }
}

#[test]
fn the_tutorial_names_gestures_on_a_touch_screen() {
    let mut h = hamlet();
    let lesson = larkfield::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    for l in h.spoken() {
        no_keys(&l);
    }
}
