//! Safecracker on a touch screen: every command by gesture, and help and
//! the tutorial naming gestures.

use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, State};
use parlor_core::Parlor;
use safecracker::rules::Mode;
use safecracker::Crack;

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

fn base() -> Headless<Parlor> {
    let mut h = Headless::new(Default::default(), Lobby);
    h.app.ctx.set_uses_touch(true);
    h
}

/// The practice dial on a touch screen.
fn dial() -> Headless<Parlor> {
    let mut h = base();
    h.app.ctx.push(Crack::with_seed(Mode::Practice, 42));
    h.frame(0.0);
    h
}

fn spoke(h: &Headless<Parlor>, part: &str) -> bool {
    h.spoken().iter().any(|l| l.contains(part))
}

/// The number under the mark, read with a triple tap.
fn number(h: &mut Headless<Parlor>) -> i32 {
    h.clear();
    h.gesture(Gesture::TRIPLE_TAP);
    let said = h.spoken().last().cloned().unwrap_or_default();
    said.trim_end_matches('.')
        .parse()
        .unwrap_or_else(|_| panic!("{said:?}"))
}

#[test]
fn the_dial_takes_play_gestures() {
    let h = dial();
    assert_eq!(
        State::touch_mode(&Crack::with_seed(Mode::Practice, 42)),
        TouchMode::Play
    );
    assert!(
        spoke(&h, "two-finger flick down pauses"),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn flicks_turn_and_spin_the_dial() {
    let mut h = dial();
    let start = number(&mut h);
    h.gesture(Gesture::FLICK_RIGHT);
    assert_eq!(number(&mut h), (start + 1) % 100);
    h.gesture(Gesture::FLICK_LEFT);
    assert_eq!(number(&mut h), start);
    h.gesture(Gesture::FLICK_UP);
    assert_eq!(number(&mut h), (start + 10) % 100);
    h.gesture(Gesture::FLICK_DOWN);
    assert_eq!(number(&mut h), start);
}

#[test]
fn a_swipe_and_hold_keeps_turning() {
    let mut h = dial();
    let start = number(&mut h);
    h.stroke(1, (60.0, 0.0), 0.08, false);
    for _ in 0..30 {
        h.frame(0.05);
    }
    h.lift_stroke(1, (60.0, 0.0));
    let moved = (number(&mut h) - start).rem_euclid(100);
    assert!(moved > 1, "moved {moved}");
}

#[test]
fn taps_and_two_finger_flicks_answer() {
    let mut h = dial();
    for (gesture, said) in [
        (Gesture::TAP, "Dial at"),
        (Gesture::TWO_FINGER_FLICK_LEFT, ""),
        (Gesture::TWO_FINGER_FLICK_RIGHT, ""),
        (Gesture::DOUBLE_TAP, ""),
    ] {
        h.clear();
        h.gesture(gesture);
        h.frame(0.05);
        assert!(
            !h.spoken().is_empty() && spoke(&h, said),
            "{gesture:?}: {:?}",
            h.spoken()
        );
    }
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = dial();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = dial();
    let help = State::help(&Crack::with_seed(Mode::Practice, 42), &h.app.ctx);
    assert!(help.contains("Double tap sets the wheel"), "{help}");
    no_key_names(&help);
}

#[test]
fn help_md_has_a_touch_version_of_each_topic_that_names_keys() {
    let all = parlor_core::help::topics(safecracker::HELP);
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
    let mut h = base();
    let lesson = safecracker::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    h.frame(0.1);
    let said = h.spoken().join(" ");
    assert!(
        said.contains("Flick left turns the dial one number down"),
        "{said}"
    );
    no_key_names(&said);
}
