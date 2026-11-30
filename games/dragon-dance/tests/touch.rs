//! Dragon Dance on a touch screen: lanes by flick, rearing by double tap.

use crate::common::*;
use dragon_dance::dance::DANCE_NAME;
use dragon_dance::{sound, Mode, HELP};
use hearken::{Gesture, Headless, Tuning};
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

fn touch_dance() -> Headless<Parlor> {
    let mut h = dance(Mode::Street(1));
    h.app.ctx.set_uses_touch(true);
    h
}

#[test]
fn flicks_move_the_head_one_lane() {
    let mut h = touch_dance();
    h.clear();
    h.gesture(Gesture::FLICK_LEFT);
    assert_eq!(h.spoken(), ["Lane 1."]);
    h.clear();
    h.stroke(1, (60.0, 0.0), 0.08, true);
    h.frame(0.01);
    assert_eq!(h.spoken(), ["Lane 2, the pearl."]);
}

#[test]
fn every_play_command_has_a_gesture() {
    let mut h = touch_dance();
    wait(&mut h, 1.0);
    for g in [
        Gesture::FLICK_LEFT,
        Gesture::FLICK_RIGHT,
        Gesture::DOUBLE_TAP,
        Gesture::TRIPLE_TAP,
        Gesture::FLICK_UP,
        Gesture::FLICK_DOWN,
        Gesture::TAP,
        Gesture::TWO_FINGER_FLICK_LEFT,
        Gesture::TWO_FINGER_FLICK_RIGHT,
    ] {
        h.clear();
        h.gesture(g);
        assert!(answered(&h), "{g:?} is silent");
        assert_eq!(h.app.top_name(), DANCE_NAME, "{g:?}");
    }
}

#[test]
fn a_double_tap_reported_late_still_rears_on_the_gong() {
    let mut h = touch_dance();
    let late = Tuning::default().double_tap_seconds;
    let mut rears = 0;
    for _ in 0..(90 * 60) {
        if h.app.top_name() != DANCE_NAME {
            break;
        }
        let (lane, pearl) = lanes(&h);
        if lane < pearl {
            h.gesture(Gesture::FLICK_RIGHT);
        } else if lane > pearl {
            h.gesture(Gesture::FLICK_LEFT);
        }
        let gong = played(&h, sound::GONG) || played(&h, sound::GREAT_GONG);
        h.clear();
        if gong {
            wait(&mut h, late);
            h.gesture(Gesture::DOUBLE_TAP);
            assert!(played(&h, sound::REAR_PERFECT), "{:?}", h.played());
            assert!(!played(&h, sound::GONG_MISSED));
            rears += 1;
            if rears == 2 {
                return;
            }
        }
        h.frame(1.0 / 60.0);
    }
    panic!("only {rears} gongs");
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = touch_dance();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn the_street_names_gestures_on_a_touch_screen() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    h.clear();
    dragon_dance::dance::start(
        &mut h.app.ctx,
        dragon_dance::Launch {
            mode: Mode::Street(1),
            seed: SEED,
        },
    );
    h.frame(0.0);
    no_key_names(&h.spoken());
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_UP);
    let mut said = h.spoken();
    if h.app.top_name() == "pages" {
        said.extend(h.app.top_lines());
    }
    no_key_names(&said);
}

#[test]
fn touch_help_names_gestures() {
    assert_touch_help(HELP);
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    let lesson = dragon_dance::tutorial::lesson(&mut h.app.ctx);
    h.clear();
    h.app.ctx.push(lesson);
    h.frame(0.0);
    let spoken = h.spoken();
    assert!(!spoken.is_empty());
    no_key_names(&spoken);
    assert!(!spoken.join(" ").contains(", and Triple tap"), "{spoken:?}");
}
