//! Touch: the rail's gestures shift, boost, fire and pause, and the help
//! names gestures on a touch screen.

use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, State};
use neon_rail::profile::Profile;
use neon_rail::rules::Mode;
use neon_rail::screens::{Launch, RunScreen};
use neon_rail::HELP;
use parlor_core::help::{topics, topics_for};
use parlor_core::{Date, Parlor};

const TODAY: Date = Date::new(2026, 10, 16);

struct Base;

impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _: &Ctx<Parlor>) -> String {
        String::new()
    }
}

fn rail() -> Headless<Parlor> {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(TODAY);
    h.app.ctx.set_uses_touch(true);
    Profile {
        met: neon_rail::rules::all_met(),
        tutorial_complete: true,
        runs_completed: 1,
        ..Profile::default()
    }
    .save(&mut h.app.ctx);
    let launch = Launch {
        mode: Mode::BlackSky,
        seed: Some(7),
        day: Some(TODAY),
    };
    let screen = RunScreen::start(&mut h.app.ctx, launch);
    h.app.ctx.push(screen);
    h.frame(0.0);
    h.clear();
    h
}

const KEY_WORDS: [&str; 9] = [
    "Space", "Escape", "Tab", "arrow", "F1", "F2", "Enter", "S:", "H:",
];

fn assert_no_keys(text: &str) {
    for word in KEY_WORDS {
        assert!(!text.contains(word), "{word:?} in touch text: {text}");
    }
}

fn status(h: &Headless<Parlor>) -> String {
    h.app.top_lines().join(" ")
}

#[test]
fn the_rail_takes_gestures_in_play() {
    let h = rail();
    assert_eq!(h.app.top_name(), "neon_rail_run");
    let screen = RunScreen::start(
        &mut rail().app.ctx,
        Launch {
            mode: Mode::BlackSky,
            seed: Some(7),
            day: Some(TODAY),
        },
    );
    assert_eq!(screen.touch_mode(), TouchMode::Play);
}

#[test]
fn flicks_shift_lanes() {
    let mut h = rail();
    assert!(status(&h).contains("Center lane"), "{}", status(&h));
    h.gesture(Gesture::FLICK_LEFT);
    assert!(status(&h).contains("Left lane"), "{}", status(&h));
    h.gesture(Gesture::FLICK_RIGHT);
    h.gesture(Gesture::FLICK_RIGHT);
    assert!(status(&h).contains("Right lane"), "{}", status(&h));
}

#[test]
fn taps_and_flicks_use_the_tools() {
    let mut h = rail();
    for gesture in [
        Gesture::DOUBLE_TAP,
        Gesture::TRIPLE_TAP,
        Gesture::FLICK_DOWN,
        Gesture::FLICK_UP,
    ] {
        let before = (status(&h), h.played().len(), h.spoken().len());
        h.gesture(gesture);
        h.frame(1.0 / 60.0);
        let after = (status(&h), h.played().len(), h.spoken().len());
        assert_ne!(before, after, "{gesture:?} did nothing");
    }
}

#[test]
fn tap_and_two_finger_flicks_speak() {
    let mut h = rail();
    for gesture in [
        Gesture::TAP,
        Gesture::TWO_FINGER_FLICK_LEFT,
        Gesture::TWO_FINGER_FLICK_RIGHT,
    ] {
        h.clear();
        h.gesture(gesture);
        assert!(!h.spoken().is_empty(), "{gesture:?} said nothing");
    }
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = rail();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn f1_names_gestures() {
    let h = rail();
    let screen = RunScreen::start(
        &mut rail().app.ctx,
        Launch {
            mode: Mode::BlackSky,
            seed: Some(7),
            day: Some(TODAY),
        },
    );
    let help = screen.help(&h.app.ctx);
    assert!(help.contains("Double tap activates boost"), "{help}");
    assert!(
        help.contains("two-finger flick down opens the pause menu"),
        "{help}"
    );
    assert_no_keys(&help);
}

#[test]
fn touch_help_names_gestures() {
    let all = topics(HELP);
    let touch = topics_for(&all, true);
    for topic in &touch {
        for page in &topic.pages {
            assert_no_keys(page);
        }
    }
    let controls = touch.iter().find(|t| t.title == "Controls").unwrap();
    assert!(controls
        .pages
        .iter()
        .any(|p| p.contains("Double tap: boost")));
    assert_eq!(topics_for(&all, false).len(), touch.len());
}
