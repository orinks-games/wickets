//! Haunted Hallways on a touch screen: gestures walk, list what you carry
//! and pause, and touch help names gestures instead of keys.

use haunted_hallways::haunt::{leave_words_for, INVENTORY};
use haunted_hallways::rules::Mode;
use haunted_hallways::{tutorial, Haunt, HELP, ID};
use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, State};
use parlor_core::{Date, Parlor, ParlorData};

struct Base;

impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _ctx: &Ctx<Parlor>) -> String {
        String::new()
    }
}

const KEY_NAMES: [&str; 9] = [
    "Space", "Enter", "Escape", "Tab", "F1", "F2", "arrow", "Press", " key ",
];

fn assert_no_keys(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key} in {text:?}");
    }
}

fn said(h: &Headless<Parlor>) -> String {
    h.spoken().join(" ")
}

fn touch<S: State<Parlor> + 'static>(
    screen: impl FnOnce(&mut Ctx<Parlor>) -> S,
) -> Headless<Parlor> {
    let data = ParlorData {
        today: Some(Date::new(2026, 10, 20)),
        ..Default::default()
    };
    let mut h = Headless::new(data, Base);
    parlor_core::menus::mark_tutorial_read(&mut h.app.ctx, ID);
    h.app.ctx.set_uses_touch(true);
    let s = screen(&mut h.app.ctx);
    h.app.ctx.push(s);
    h.frame(0.0);
    h.clear();
    h
}

#[test]
fn touch_topics_name_no_keys() {
    let topics: Vec<&str> = HELP
        .split("\n## ")
        .filter(|t| {
            t.lines()
                .next()
                .unwrap_or("")
                .ends_with(" on a touch screen")
        })
        .collect();
    assert!(topics.len() >= 4);
    for topic in topics {
        assert_no_keys(topic);
    }
}

fn haunt() -> Headless<Parlor> {
    touch(|_| Haunt::with_seed(Mode::Climb(1), 42))
}

#[test]
fn gestures_walk_list_and_pause() {
    let mut h = haunt();
    assert_eq!(h.app.top_name(), "haunted_hallways_haunt");
    assert_eq!(
        State::<Parlor>::touch_mode(&Haunt::new(Mode::Climb(1))),
        TouchMode::Play
    );
    h.gesture(INVENTORY);
    assert!(said(&h).contains("You carry nothing."), "{:?}", h.spoken());
    h.lift(INVENTORY);
    for g in [Gesture::TAP, Gesture::TWO_FINGER_FLICK_LEFT] {
        h.clear();
        h.gesture(g);
        assert!(!h.spoken().is_empty(), "{g:?} said nothing");
    }
    h.clear();
    h.gesture(Gesture::FLICK_UP);
    h.frame(0.5);
    assert!(!h.played().is_empty() || !h.spoken().is_empty());
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = haunt();
    let text = Haunt::with_seed(Mode::Climb(1), 42).help(&h.app.ctx);
    assert!(
        text.contains("touch and hold lists what you carry"),
        "{text}"
    );
    assert!(text.contains("two-finger flick down pauses"), "{text}");
    assert_no_keys(&text);
    let leave = leave_words_for(&h.app.ctx, Mode::Climb(2));
    assert!(
        leave.starts_with("A two-finger flick down pauses"),
        "{leave}"
    );
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = touch(tutorial::lesson);
    h.frame(0.1);
    assert_no_keys(&said(&h));
}
