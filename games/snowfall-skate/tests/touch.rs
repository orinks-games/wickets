//! Snowfall Skate by gesture, as on a phone with no keyboard.

use hearken::touch::Gesture;
use hearken::Headless;
use parlor_core::{Date, Parlor, ParlorData};
use snowfall_skate::play::{Mode, SkateScreen, SPIN_GESTURE};
use snowfall_skate::tutorial;
use snowfall_skate::{title_with_seed, HELP};

const DT: f64 = 0.02;

fn phone() -> Headless<Parlor> {
    let data = ParlorData {
        today: Some(Date::new(2026, 12, 9)),
        ..Default::default()
    };
    let mut h = Headless::new(data, title_with_seed(0x5e1f));
    h.app.ctx.set_uses_touch(true);
    h.clear();
    h
}

fn frames(h: &mut Headless<Parlor>, seconds: f64) {
    for _ in 0..(seconds / DT).round() as u32 {
        h.frame(DT);
    }
}

#[test]
fn the_tutorial_names_gestures() {
    let mut h = phone();
    let pond = tutorial::pond(&mut h.app.ctx);
    let lesson = tutorial::lesson_on(&mut h.app.ctx, pond);
    let prompts = lesson.prompts().join(" ");
    assert!(
        prompts.starts_with(
            "Double tap pushes off onto the ice. Push off now. Swipe and hold left or right"
        ),
        "{prompts}"
    );
    assert!(
        prompts.contains("Touch and hold until the spin is ready"),
        "{prompts}"
    );
    for key in ["Space", "arrow", "Hold the"] {
        assert!(!prompts.contains(key), "{key} in {prompts}");
    }
}

#[test]
fn gestures_push_off_lean_and_spin() {
    let mut h = phone();
    let pond = tutorial::pond(&mut h.app.ctx);
    let lesson = tutorial::lesson_on(&mut h.app.ctx, pond.clone());
    h.app.ctx.push(lesson);
    h.frame(0.0);
    h.gesture(Gesture::DOUBLE_TAP);
    frames(&mut h, 0.6);
    assert!(pond.with(|s| s.skate.started()));

    // Swipe and hold leans for as long as the finger stays down.
    let x0 = pond.with(|s| s.skate.x);
    h.gesture(Gesture::HOLD_RIGHT);
    frames(&mut h, 0.5);
    h.lift(Gesture::HOLD_RIGHT);
    let x1 = pond.with(|s| s.skate.x);
    assert!(x1 > x0 + 20.0, "{x0} to {x1}");
    frames(&mut h, 0.5);
    assert!((pond.with(|s| s.skate.x) - x1).abs() < 0.01);

    // A flick moves one lane and stops there.
    h.gesture(Gesture::FLICK_LEFT);
    frames(&mut h, 2.0);
    let lane = pond.with(|s| snowfall_skate::rules::nearest_lane(s.skate.x));
    let x2 = pond.with(|s| s.skate.x);
    assert_eq!(
        lane,
        snowfall_skate::rules::nearest_lane(x1) - 1,
        "{x1} to {x2}"
    );
    assert!(
        (x2 - snowfall_skate::rules::lane_x(lane)).abs() < 2.0,
        "{x2}"
    );

    // Touch and hold winds a spin; lifting once it is ready lands it.
    h.clear();
    h.gesture(SPIN_GESTURE);
    assert!(pond.with(|s| s.skate.spinning()));
    for _ in 0..200 {
        if pond.with(|s| s.skate.spin_ready()) {
            break;
        }
        h.frame(DT);
    }
    assert!(pond.with(|s| s.skate.spin_ready()));
    h.lift(SPIN_GESTURE);
    h.frame(DT);
    assert_eq!(pond.with(|s| s.skate.tally.spins), 1, "{:?}", h.spoken());
}

#[test]
fn a_double_tap_while_moving_is_a_stride_and_names_the_hold() {
    let mut h = phone();
    let screen = SkateScreen::with_seed(&mut h.app.ctx, Mode::Practice, 7);
    h.app.ctx.push(screen);
    h.frame(0.0);
    h.gesture(Gesture::DOUBLE_TAP);
    frames(&mut h, 0.6);
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    h.frame(DT);
    assert!(
        h.spoken()
            .iter()
            .any(|l| l == "A stride. Touch and hold longer for a spin."),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn touch_help_names_gestures_not_keys() {
    let mut h = phone();
    let screen = SkateScreen::with_seed(&mut h.app.ctx, Mode::Practice, 7);
    let controls = screen.controls(&h.app.ctx);
    assert!(
        controls.contains("Touch and hold to wind a spin"),
        "{controls}"
    );
    let topic = HELP
        .split("## Controls on a touch screen")
        .nth(1)
        .and_then(|t| t.split("\n## ").next())
        .unwrap();
    for key in ["Space", "arrow", "Escape", "F1", "S:", "H:"] {
        assert!(!topic.contains(key), "{key} in {topic}");
        assert!(!controls.contains(key), "{key} in {controls}");
    }
}
