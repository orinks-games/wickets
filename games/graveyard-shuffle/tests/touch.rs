//! Graveyard Shuffle on a touch screen: each monster's gesture dances its
//! move, a tap's wait for a second tap is not held against the step, and
//! touch help names gestures instead of keys.

use crate::common::{floor, title, SEED};
use graveyard_shuffle::play::{lateness_ms, PLAY_NAME};
use graveyard_shuffle::rules::{Dance, Ev, Judgment, Plan};
use graveyard_shuffle::songs::{NIGHTS, SONGS};
use graveyard_shuffle::{tutorial, Floor, Mode, HELP};
use hearken::touch::{Gesture, TouchMode};
use hearken::{InputEvent, State};
use parlor_core::{FixedStep, Rng};

const KEY_NAMES: [&str; 9] = [
    "Space", "Enter", "Escape", "Tab", "F1", "F2", "arrow", "Press", " key ",
];

fn assert_no_keys(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key} in {text:?}");
    }
}

fn said(h: &hearken::Headless<parlor_core::Parlor>) -> String {
    h.spoken().join(" ")
}

#[test]
fn the_floor_takes_gestures() {
    let (mut h, _) = floor(Mode::Set(1));
    h.app.ctx.set_uses_touch(true);
    assert_eq!(h.app.top_name(), PLAY_NAME);
    let f = Floor::with_seed(&mut h.app.ctx, Mode::Set(1), SEED);
    assert_eq!(State::touch_mode(&f), TouchMode::Play);
}

#[test]
fn move_gestures_preview_monsters_and_a_double_tap_starts() {
    let (mut h, _) = floor(Mode::Set(1));
    h.app.ctx.set_uses_touch(true);
    for (g, monster) in [
        (Gesture::FLICK_DOWN, "zombie"),
        (Gesture::FLICK_UP, "skeleton"),
    ] {
        h.clear();
        h.gesture(g);
        assert!(
            said(&h).to_lowercase().contains(monster),
            "{:?}",
            h.spoken()
        );
    }
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    h.frame(3.0);
    assert!(!h.spoken().is_empty());
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let (mut h, _) = floor(Mode::Set(3));
    h.app.ctx.set_uses_touch(true);
    let f = Floor::with_seed(&mut h.app.ctx, Mode::Set(3), SEED);
    let text = f.help(&h.app.ctx);
    assert!(text.contains("double tap"), "{text}");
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
    assert_eq!(topics.len(), 5);
    for topic in topics {
        assert_no_keys(topic);
    }
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = title();
    h.app.ctx.set_uses_touch(true);
    let lesson = tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.1);
    let text = said(&h);
    assert!(text.contains("ouble tap"), "{text}");
    assert_no_keys(&text);
}

#[test]
fn only_single_and_double_taps_arrive_late() {
    let late = |g| lateness_ms(&InputEvent::gesture(g));
    assert_eq!(late(Gesture::DOUBLE_TAP), 280);
    assert_eq!(late(Gesture::TAP), 280);
    assert_eq!(late(Gesture::TRIPLE_TAP), 0);
    assert_eq!(late(Gesture::FLICK_LEFT), 0);
}

#[test]
fn a_late_double_tap_is_judged_when_it_was_made() {
    let plan = Plan::new(&SONGS[0], &NIGHTS[0].level, &mut Rng::seeded(7));
    let mut d = Dance::new(plan, false);
    d.input_lag_ms = 280;
    let mut clock = FixedStep::hz(1000.0);
    let c = d.plan.calls[0];
    let at = d.time_of(c.beat as i64) + 280;
    while d.now() < at {
        let mut out = Vec::new();
        clock.advance(0.001, |_| d.tick(&mut out));
    }
    let mut twin = d.clone();
    assert!(!twin.press(c.step).iter().any(|e| matches!(
        e,
        Ev::Judged {
            judgment: Judgment::SpotOn,
            ..
        }
    )));
    assert!(d.press_late(c.step, 280).iter().any(|e| matches!(
        e,
        Ev::Judged {
            judgment: Judgment::SpotOn,
            ..
        }
    )));
}
