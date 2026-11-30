//! Cupid's Quiver on a touch screen: turning by flick, drawing by touch
//! and hold.

use crate::common::*;
use cupids_quiver::field::{DRAW_GESTURE, FIELD_NAME};
use cupids_quiver::rules::Mode;
use cupids_quiver::{sound, HELP};
use hearken::{Gesture, Headless};
use parlor_core::testkit::answered;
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

fn touch_field() -> Headless<Parlor> {
    let mut h = field(Mode::Rooftops);
    h.app.ctx.set_uses_touch(true);
    h
}

#[test]
fn a_touch_and_hold_draws_and_lifting_at_full_draw_shoots() {
    let mut h = touch_field();
    h.clear();
    h.gesture(DRAW_GESTURE);
    wait(&mut h, 0.3);
    h.lift(DRAW_GESTURE);
    wait(&mut h, 0.1);
    assert!(played(&h, sound::SLACK));
    assert!(spoke(&h, "Too soon"), "{:?}", h.spoken());
    assert!(status_line(&h).contains("10 arrows left"));
    h.clear();
    h.gesture(DRAW_GESTURE);
    wait(&mut h, 1.0);
    assert!(!played(&h, sound::LOOSE), "the arrow waits for the lift");
    h.lift(DRAW_GESTURE);
    wait(&mut h, 0.1);
    assert!(played(&h, sound::LOOSE));
    assert!(status_line(&h).contains("9 arrows left"));
}

#[test]
fn a_double_tap_while_aiming_does_not_start_a_draw() {
    let mut h = touch_field();
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    wait(&mut h, 0.5);
    assert!(!played(&h, sound::SLACK), "{:?}", h.played());
    assert!(!spoke(&h, "Too soon"), "{:?}", h.spoken());
    assert!(status_line(&h).contains("10 arrows left"));
}

#[test]
fn a_real_touch_and_hold_through_the_recognizer_shoots() {
    let mut h = touch_field();
    h.clear();
    h.stroke(1, (0.0, 0.0), 0.0, false);
    wait(&mut h, 1.6);
    h.lift_stroke(1, (0.0, 0.0));
    wait(&mut h, 0.1);
    assert!(played(&h, sound::LOOSE), "{:?}", h.played());
    assert!(status_line(&h).contains("9 arrows left"));
}

#[test]
fn flicks_turn_the_bow_and_a_swipe_and_hold_keeps_turning() {
    let mut h = touch_field();
    h.clear();
    h.gesture(Gesture::FLICK_LEFT);
    let once = h.played().iter().filter(|k| *k == sound::TICK).count();
    assert!(once >= 1, "{:?}", h.played());
    h.clear();
    h.stroke(1, (60.0, 0.0), 0.08, false);
    wait(&mut h, 1.2);
    h.lift_stroke(1, (60.0, 0.0));
    let held = h.played().iter().filter(|k| *k == sound::TICK).count();
    assert!(held > once, "{:?}", h.played());
}

#[test]
fn every_play_command_has_a_gesture() {
    let mut h = touch_field();
    for g in [
        Gesture::FLICK_LEFT,
        Gesture::FLICK_RIGHT,
        Gesture::FLICK_UP,
        Gesture::FLICK_DOWN,
        Gesture::TRIPLE_TAP,
        Gesture::TAP,
        Gesture::TWO_FINGER_FLICK_LEFT,
        Gesture::TWO_FINGER_FLICK_RIGHT,
        DRAW_GESTURE,
    ] {
        h.clear();
        h.gesture(g);
        assert!(answered(&h), "{g:?} is silent");
        if g == DRAW_GESTURE {
            h.lift(g);
        }
        wait(&mut h, 0.1);
        assert_eq!(h.app.top_name(), FIELD_NAME, "{g:?}");
    }
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = touch_field();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn the_sky_names_gestures_on_a_touch_screen() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    h.clear();
    h.app.ctx.push(cupids_quiver::field::Field::new(
        cupids_quiver::field::Launch::seeded(Mode::Rooftops, SEED),
    ));
    h.frame(0.0);
    no_key_names(&h.spoken());
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_UP);
    let mut said = h.spoken();
    if h.app.top_name() == "pages" {
        said.extend(h.app.top_lines());
    }
    no_key_names(&said);
    assert!(said.join(" ").contains("Touch and hold"), "{said:?}");
}

#[test]
fn touch_help_names_gestures() {
    assert_touch_help(HELP);
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    let lesson = cupids_quiver::tutorial::lesson(&mut h.app.ctx);
    h.clear();
    h.app.ctx.push(lesson);
    h.frame(0.0);
    let spoken = h.spoken();
    assert!(!spoken.is_empty());
    no_key_names(&spoken);
}
