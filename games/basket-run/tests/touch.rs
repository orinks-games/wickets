//! Basket Run on a touch screen: the meadow played by gesture.

use basket_run::{sound, title_with_seed, HELP};
use hearken::{Gesture, Headless};
use parlor_core::testkit::answered;
use parlor_core::{Date, Parlor, ParlorData};

const SEED: u64 = 0xE66;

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

fn title() -> Headless<Parlor> {
    let data = ParlorData {
        today: Some(Date::new(2026, 10, 16)),
        ..Default::default()
    };
    let mut h = Headless::new(data, title_with_seed(SEED));
    parlor_core::pace::set(&mut h.app.ctx, basket_run::ID, parlor_core::Pace::Quick);
    h.app.ctx.set_uses_touch(true);
    h.frame(0.0);
    h
}

/// The title, then Play by gesture: the first row.
fn meadow() -> Headless<Parlor> {
    let mut h = title();
    h.gesture(Gesture::THREE_FINGER_FLICK_UP);
    h.gesture(Gesture::DOUBLE_TAP);
    assert_eq!(h.app.top_name(), "basket_run_run");
    h
}

fn played(h: &Headless<Parlor>, key: &str) -> bool {
    h.played().iter().any(|k| k == key)
}

#[test]
fn the_meadow_opens_by_gesture_and_names_gestures() {
    let mut h = title();
    h.gesture(Gesture::THREE_FINGER_FLICK_UP);
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert_eq!(h.app.top_name(), "basket_run_run");
    for _ in 0..40 {
        h.frame(0.05);
    }
    no_key_names(&h.spoken());
}

#[test]
fn every_play_command_has_a_gesture() {
    let mut h = meadow();
    h.gesture(Gesture::DOUBLE_TAP); // start the round
    for _ in 0..20 {
        h.frame(0.05);
    }
    for g in [
        Gesture::FLICK_RIGHT,
        Gesture::FLICK_LEFT,
        Gesture::TRIPLE_TAP,
        Gesture::TAP,
        Gesture::DOUBLE_TAP,
        Gesture::TWO_FINGER_FLICK_LEFT,
        Gesture::TWO_FINGER_FLICK_RIGHT,
    ] {
        h.app.ctx.stop_speech();
        h.frame(0.01);
        while h.app.top_name() == "pages" {
            h.gesture(Gesture::DOUBLE_TAP);
        }
        h.clear();
        h.gesture(g);
        assert!(answered(&h), "{g:?} is silent");
        assert_eq!(h.app.top_name(), "basket_run_run", "{g:?}");
    }
}

#[test]
fn a_flick_steps_one_lane_and_the_triple_tap_rings_the_cart() {
    let mut h = meadow();
    h.gesture(Gesture::DOUBLE_TAP);
    h.clear();
    h.gesture(Gesture::FLICK_RIGHT);
    assert!(played(&h, sound::STEP) || played(&h, sound::EDGE));
    h.clear();
    h.gesture(Gesture::TRIPLE_TAP);
    assert!(played(&h, sound::BEACON));
}

#[test]
fn a_real_flick_through_the_recognizer_steps() {
    let mut h = meadow();
    h.gesture(Gesture::DOUBLE_TAP);
    h.clear();
    h.stroke(1, (60.0, 0.0), 0.08, true);
    h.frame(0.05);
    assert!(
        played(&h, sound::STEP) || played(&h, sound::EDGE),
        "{:?}",
        h.played()
    );
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = meadow();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn touch_help_names_gestures() {
    assert_touch_help(HELP);
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = title();
    let lesson = basket_run::tutorial::lesson(&mut h.app.ctx);
    h.clear();
    h.app.ctx.push(lesson);
    h.frame(0.0);
    let spoken = h.spoken();
    assert!(!spoken.is_empty());
    no_key_names(&spoken);
}
