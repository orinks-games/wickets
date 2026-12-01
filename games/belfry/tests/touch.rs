//! Belfry on a touch screen: every command by gesture, and help naming
//! gestures.

use belfry::rules::Mode;
use belfry::Tower;
use hearken::touch::Gesture;
use hearken::{Ctx, Headless, State};
use parlor_core::Parlor;

const KEY_NAMES: [&str; 8] = [
    "Space", "Tab", "Escape", "F1", " arrow", "Press S", "Press R", "Press H",
];

fn no_key_names(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key:?} in {text:?}");
    }
}

/// A screen standing in for the launcher.
struct Lobby;

impl State<Parlor> for Lobby {
    fn name(&self) -> &'static str {
        "lobby"
    }
    fn help(&self, _ctx: &Ctx<Parlor>) -> String {
        String::new()
    }
}

/// A Village peal on a touch screen.
fn tower() -> Headless<Parlor> {
    let mut h = Headless::new(Default::default(), Lobby);
    h.app.ctx.set_uses_touch(true);
    h.app.ctx.push(Tower::with_seed(Mode::Village, 42));
    h.frame(0.0);
    h
}

/// Lets a row or an answer ring out.
fn settle(h: &mut Headless<Parlor>) {
    for _ in 0..40 {
        h.frame(0.1);
    }
}

fn spoke(h: &Headless<Parlor>, part: &str) -> bool {
    h.spoken().iter().any(|l| l.contains(part))
}

#[test]
fn the_tower_takes_play_gestures() {
    let h = tower();
    assert_eq!(
        State::touch_mode(&Tower::with_seed(Mode::Village, 42)),
        hearken::touch::TouchMode::Play
    );
    assert!(
        spoke(
            &h,
            "Double tap rings the row, triple tap plays it back. Tap gives the status"
        ),
        "{:?}",
        h.spoken()
    );
    assert!(
        spoke(&h, "two-finger flick down pauses"),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn flicks_move_and_change_bells() {
    let mut h = tower();
    for (gesture, said) in [
        (Gesture::FLICK_RIGHT, "Place 2"),
        (Gesture::FLICK_LEFT, "Place 1"),
        (Gesture::FLICK_UP, "Bell"),
        (Gesture::FLICK_DOWN, "Bell"),
        (Gesture::TRIPLE_TAP, "Your row"),
        (Gesture::TAP, "Row 1"),
    ] {
        h.clear();
        h.gesture(gesture);
        settle(&mut h);
        assert!(spoke(&h, said), "{gesture:?}: {:?}", h.spoken());
    }
}

#[test]
fn a_double_tap_rings_and_a_gesture_skips_to_the_answer() {
    let mut h = tower();
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    h.frame(0.05);
    h.gesture(Gesture::TAP);
    h.frame(0.05);
    assert!(spoke(&h, "misplaced"), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_LEFT);
    settle(&mut h);
    assert!(spoke(&h, "Row 1"), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_RIGHT);
    settle(&mut h);
    assert!(spoke(&h, "Hint"), "{:?}", h.spoken());
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = tower();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = tower();
    let help = State::help(&Tower::with_seed(Mode::Village, 42), &h.app.ctx);
    assert!(
        help.contains("Double tap rings the row, triple tap plays it back. Tap gives the status"),
        "{help}"
    );
    no_key_names(&help);
}

#[test]
fn help_md_has_a_touch_version_of_each_topic_that_names_keys() {
    let all = parlor_core::help::topics(belfry::HELP);
    let touch = parlor_core::help::topics_for(&all, true);
    assert_eq!(
        touch.len(),
        parlor_core::help::topics_for(&all, false).len()
    );
    for topic in &touch {
        for page in &topic.pages {
            no_key_names(page);
        }
    }
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = Headless::new(Default::default(), Lobby);
    h.app.ctx.set_uses_touch(true);
    let lesson = belfry::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    h.frame(0.1);
    let said = h.spoken().join(" ");
    assert!(said.contains("Flick up steps"), "{said}");
    no_key_names(&said);
    h.clear();
    h.gesture(Gesture::FLICK_UP);
    assert!(spoke(&h, "Bell 2"), "{:?}", h.spoken());
}
