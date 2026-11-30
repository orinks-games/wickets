//! Harvest Feast on a touch screen: gestures cook, move and pause, and
//! touch help names gestures instead of keys.

use harvest_feast::{tutorial, Kitchen, Mode, HELP, ID};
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

fn kitchen() -> Headless<Parlor> {
    touch(|_| Kitchen::new(Mode::Course(1)))
}

#[test]
fn gestures_cook_move_and_pause() {
    let mut h = kitchen();
    assert_eq!(h.app.top_name(), "harvest_feast_kitchen");
    assert_eq!(
        State::<Parlor>::touch_mode(&Kitchen::new(Mode::Course(1))),
        TouchMode::Play
    );
    h.gesture(Gesture::DOUBLE_TAP);
    h.frame(0.1);
    for g in [
        Gesture::FLICK_UP,
        Gesture::FLICK_DOWN,
        Gesture::TRIPLE_TAP,
        Gesture::TAP,
    ] {
        h.clear();
        h.gesture(g);
        assert!(!h.spoken().is_empty(), "{g:?} said nothing");
    }
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = kitchen();
    let text = Kitchen::new(Mode::Course(1)).help(&h.app.ctx);
    assert!(text.contains("Double tap starts"), "{text}");
    assert!(text.contains("two-finger flick down pauses"), "{text}");
    assert!(!text.contains("number"), "{text}");
    assert_no_keys(&text);
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = touch(tutorial::lesson);
    h.frame(0.1);
    let text = format!("{} {}", said(&h), h.app.top_lines().join(" "));
    assert_no_keys(&text);
}
