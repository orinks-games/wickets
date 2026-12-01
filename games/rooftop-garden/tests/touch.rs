//! The garden on a touch screen: every command has a gesture.

use hearken::touch::Gesture;
use hearken::Headless;
use parlor_core::{Parlor, ParlorData, Rng};
use rooftop_garden::rules::Garden;
use rooftop_garden::screens::{
    controls_text, keys, RunScreen, BENCH, COLD_FRAME, COMPOST, LIST, POTTING, REQUESTS, RUN_NAME,
};

fn garden() -> Headless<Parlor> {
    let mut h = Headless::new(
        ParlorData::default(),
        RunScreen::new(Garden::home(Rng::seeded(1)), None),
    );
    h.app.ctx.set_uses_touch(true);
    h.clear();
    h
}

fn spoke(h: &Headless<Parlor>, needle: &str) -> bool {
    h.spoken().iter().any(|l| l.contains(needle))
}

#[test]
fn touch_and_hold_sits_on_the_bench_and_gets_up() {
    let mut h = garden();
    h.gesture(BENCH);
    h.frame(0.5);
    h.lift(BENCH);
    assert!(spoke(&h, "On the bench"), "{:?}", h.spoken());
    h.clear();
    h.gesture(BENCH);
    h.lift(BENCH);
    assert!(spoke(&h, "You get up"), "{:?}", h.spoken());
}

#[test]
fn three_finger_gestures_reach_the_garden_commands() {
    let mut h = garden();
    h.gesture(LIST);
    assert!(spoke(&h, "Row 1"), "{:?}", h.spoken());
    for g in [REQUESTS, COLD_FRAME, POTTING] {
        h.clear();
        h.gesture(g);
        assert!(!h.spoken().is_empty(), "{g:?} said nothing");
    }
}

#[test]
fn a_three_finger_flick_down_composts_after_asking() {
    let mut h = garden();
    let planted = (0..9).find(|_| {
        let here = h.app.top_lines()[0].clone();
        if here.contains("empty") || !h.app.top_name().starts_with("rooftop") {
            h.gesture(Gesture::FLICK_RIGHT);
            false
        } else {
            true
        }
    });
    assert!(planted.is_some(), "{:?}", h.app.top_lines());
    h.clear();
    h.gesture(COMPOST);
    assert_ne!(h.app.top_name(), RUN_NAME, "{:?}", h.spoken());
}

#[test]
fn shared_gestures_step_water_and_pause() {
    let mut h = garden();
    h.gesture(Gesture::FLICK_RIGHT);
    assert!(spoke(&h, "planter 2"), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::TAP);
    assert!(!h.spoken().is_empty());
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn touch_help_names_gestures_not_keys() {
    let h = garden();
    let text = controls_text(&h.app.ctx);
    for key in [
        "Delete", "Enter", " L ", " N ", " C ", " P ", "Escape", "Space", "Tab",
    ] {
        assert!(!text.contains(key), "{key} in {text}");
    }
    for g in [BENCH, LIST, REQUESTS, COMPOST, COLD_FRAME, POTTING] {
        assert!(text.to_lowercase().contains(&g.spoken()), "{g:?} in {text}");
    }
    let k = keys(&h.app.ctx);
    assert_eq!(k.bench, "touch and hold");
    assert_eq!(k.help, "two-finger flick up");
}
