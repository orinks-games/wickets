//! Firefly Meadow on a touch screen: gestures walk, catch, head home and
//! pause, and touch help names gestures instead of keys.

use firefly_meadow::evening::{plan_for, EVENING_NAME, HOME};
use firefly_meadow::meadow::Place;
use firefly_meadow::night::NIGHT_NAME;
use firefly_meadow::{EveningScreen, Mode, Night, HELP};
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

fn touch<S: State<Parlor> + 'static>(
    screen: impl FnOnce(&mut Ctx<Parlor>) -> S,
) -> Headless<Parlor> {
    let data = ParlorData {
        today: Some(Date::new(2026, 7, 10)),
        ..Default::default()
    };
    let mut h = Headless::new(data, Base);
    parlor_core::menus::mark_tutorial_read(&mut h.app.ctx, firefly_meadow::ID);
    h.app.ctx.set_uses_touch(true);
    let s = screen(&mut h.app.ctx);
    h.app.ctx.push(s);
    h.frame(0.0);
    h.clear();
    h
}

fn evening() -> Headless<Parlor> {
    touch(|ctx| {
        let mode = Mode::Walk(Place::Home);
        let plan = plan_for(ctx, mode);
        EveningScreen::new(ctx, plan, mode, 7)
    })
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

#[test]
fn play_screens_take_gestures() {
    let h = evening();
    assert_eq!(h.app.top_name(), EVENING_NAME);
    assert_eq!(State::<Parlor>::touch_mode(&Night::new(1)), TouchMode::Play);
}

#[test]
fn flicks_walk_to_the_edge() {
    let mut h = evening();
    for _ in 0..60 {
        h.gesture(Gesture::FLICK_UP);
        h.frame(0.3);
    }
    assert!(said(&h).contains("north edge"), "{:?}", h.spoken());
}

#[test]
fn taps_catch_release_and_read_status() {
    for g in [Gesture::DOUBLE_TAP, Gesture::TRIPLE_TAP, Gesture::TAP] {
        let mut h = evening();
        h.gesture(g);
        assert!(!h.spoken().is_empty(), "{g:?} said nothing");
        assert_eq!(h.app.top_name(), EVENING_NAME);
    }
}

#[test]
fn touch_and_hold_twice_heads_home() {
    let mut h = evening();
    h.gesture(HOME);
    assert!(
        said(&h).contains("Touch and hold again"),
        "{:?}",
        h.spoken()
    );
    h.lift(HOME);
    h.gesture(Gesture::FLICK_LEFT);
    h.clear();
    h.gesture(HOME);
    h.lift(HOME);
    assert_eq!(
        h.app.top_name(),
        EVENING_NAME,
        "a flick cancels heading home"
    );
    h.gesture(HOME);
    h.lift(HOME);
    h.frame(0.1);
    assert_ne!(h.app.top_name(), EVENING_NAME);
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = evening();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");

    let mut h = touch(|_| Night::new(3));
    assert_eq!(h.app.top_name(), NIGHT_NAME);
    h.gesture(Gesture::DOUBLE_TAP);
    h.gesture(Gesture::FLICK_LEFT);
    assert!(said(&h).contains("On your left"), "{:?}", h.spoken());
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let mut h = evening();
    let screen = {
        let ctx = &mut h.app.ctx;
        let mode = Mode::Walk(Place::Home);
        let plan = plan_for(ctx, mode);
        EveningScreen::new(ctx, plan, mode, 7)
    };
    let text = screen.help(&h.app.ctx);
    assert!(text.contains("Touch and hold heads home"), "{text}");
    assert!(text.contains("double tap while it glows"), "{text}");
    assert_no_keys(&text);
    h.gesture(Gesture::TWO_FINGER_FLICK_UP);
    assert_no_keys(&said(&h));

    let text = Night::new(3).help(&h.app.ctx);
    assert!(text.contains("double tap with the chorus"), "{text}");
    assert!(text.contains("two-finger flick down pauses"), "{text}");
    assert_no_keys(&text);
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
    assert!(topics.len() >= 5);
    for topic in topics {
        let body = topic.replace("A keyboard or controller works as well. If you change a key in Settings, the game's instructions follow your bindings.", "");
        assert_no_keys(&body);
    }
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = touch(firefly_meadow::tutorial::lesson);
    h.frame(0.1);
    let text = format!("{} {}", said(&h), h.app.top_lines().join(" "));
    h.clear();
    assert_no_keys(&text);
}
