//! Clover Jig on a touch screen: each step danced by gesture.

use crate::common::*;
use clover_jig::play::{Mode, PLAY_NAME};
use clover_jig::rules::{Ev, Judgment};
use clover_jig::tunes::Step;
use clover_jig::{sound, HELP};
use hearken::{Gesture, Headless, Tuning};
use parlor_core::Parlor;

/// Words that name a key or a key press, none of which a touch topic says.
const KEY_WORDS: [&str; 12] = [
    "Space",
    "Enter",
    "Escape",
    "Tab",
    "Left arrow",
    "Right arrow",
    "Up arrow",
    "Down arrow",
    "F1",
    "Press",
    " H ",
    " S ",
];

fn assert_touch_help(doc: &str) {
    let all = parlor_core::help::topics(doc);
    let touch: Vec<_> = all
        .iter()
        .filter(|t| t.title.ends_with(parlor_core::help::TOUCH_TOPIC))
        .collect();
    assert!(
        touch
            .iter()
            .any(|t| t.title == format!("Controls{}", parlor_core::help::TOUCH_TOPIC)),
        "no touch controls topic"
    );
    for t in &touch {
        let plain = t.title.trim_end_matches(parlor_core::help::TOUCH_TOPIC);
        let at = all.iter().position(|x| x.title == t.title).unwrap();
        assert_eq!(
            all[at + 1].title,
            plain,
            "{} comes right before its keyboard topic",
            t.title
        );
        let text = t.pages.join(" ");
        for word in KEY_WORDS {
            assert!(!text.contains(word), "{} names {word:?}: {text}", t.title);
        }
        assert!(
            ["lick", "tap", "ouch", "gesture"]
                .iter()
                .any(|w| text.contains(w)),
            "{}",
            t.title
        );
    }
    let shown = parlor_core::help::topics_for(&all, true);
    assert!(shown
        .iter()
        .all(|t| !t.title.ends_with(parlor_core::help::TOUCH_TOPIC)));
    let controls = shown.iter().find(|t| t.title == "Controls").unwrap();
    assert!(controls
        .pages
        .join(" ")
        .contains("Two-finger flick down: pause"));
}

fn no_key_names(lines: &[String]) {
    let text = lines.join(" ");
    for word in KEY_WORDS {
        assert!(!text.contains(word), "names {word:?}: {text}");
    }
}

fn gesture_for(step: Step) -> Gesture {
    match step {
        Step::Left => Gesture::FLICK_LEFT,
        Step::Right => Gesture::FLICK_RIGHT,
        Step::Hop => Gesture::DOUBLE_TAP,
        Step::Turn => Gesture::TRIPLE_TAP,
        Step::Forward => Gesture::FLICK_UP,
        Step::Back => Gesture::FLICK_DOWN,
    }
}

/// A floor on a touch screen, with its twin.
fn touch_floor(mode: Mode) -> (Headless<Parlor>, clover_jig::rules::Run) {
    let (mut h, twin) = floor(mode);
    h.app.ctx.set_uses_touch(true);
    (h, twin)
}

#[test]
fn before_the_dance_each_gesture_plays_its_step() {
    let (mut h, _) = touch_floor(Mode::Set(3));
    for step in [
        Step::Left,
        Step::Right,
        Step::Turn,
        Step::Forward,
        Step::Back,
    ] {
        h.clear();
        h.gesture(gesture_for(step));
        assert!(played(&h, sound::step_key(step)), "{step:?}");
    }
    h.clear();
    h.gesture(Gesture::FLICK_LEFT);
    assert_eq!(h.spoken(), ["Left: flick left."]);
}

#[test]
fn a_double_tap_starts_the_dance() {
    let (mut h, _) = touch_floor(Mode::Set(1));
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(spoke(&h, "Here we go. Four beats in."));
}

#[test]
fn a_hop_reported_after_its_double_tap_is_judged_when_it_was_made() {
    let (mut h, mut twin) = touch_floor(Mode::Set(1));
    let late = Tuning::default().double_tap_seconds;
    let late_ms = (late * 1000.0).round() as i64;
    twin.dance.grace_ms = late_ms;
    h.gesture(Gesture::DOUBLE_TAP);
    twin.start();
    let mut hops = 0;
    for _ in 0..40 {
        let Some(i) = twin.dance.next_open() else {
            break;
        };
        let c = twin.dance.plan.calls[i];
        let at = twin.dance.time_of(c.beat as i64);
        let delay = if c.step == Step::Hop { late_ms } else { 0 };
        while twin.dance.now() < at + delay {
            frame(&mut h, &mut twin);
        }
        h.clear();
        h.gesture(gesture_for(c.step));
        let evs = twin.press_late(c.step, delay);
        assert!(
            matches!(
                evs.first(),
                Some(Ev::Judged {
                    judgment: Judgment::SpotOn | Judgment::Good,
                    ..
                })
            ),
            "{:?} {evs:?}",
            c.step
        );
        assert!(!played(&h, sound::STUMBLE), "{:?}", c.step);
        if c.step == Step::Hop {
            hops += 1;
            if hops == 2 {
                return;
            }
        }
    }
    panic!("no two hops called");
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let (mut h, _) = touch_floor(Mode::Set(1));
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), PLAY_NAME);
}

#[test]
fn the_floor_names_gestures_on_a_touch_screen() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert_eq!(h.app.top_name(), PLAY_NAME);
    no_key_names(&h.spoken());
    assert!(spoke(&h, "flick"), "{:?}", h.spoken());
}

#[test]
fn touch_help_names_gestures() {
    assert_touch_help(HELP);
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    let lesson = clover_jig::tutorial::lesson(&mut h.app.ctx);
    h.clear();
    h.app.ctx.push(lesson);
    h.frame(0.0);
    let spoken = h.spoken();
    assert!(!spoken.is_empty());
    no_key_names(&spoken);
}
