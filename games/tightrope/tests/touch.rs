//! Tightrope on a touch screen: a flick shifts your weight once, a swipe
//! and hold adds nothing more, a double tap steps, and help names gestures.
use hearken::touch::{Gesture, TouchMode};
use hearken::{Headless, InputEvent, State};
use parlor_core::{Parlor, Rng};
use tightrope::rules::{Level, Mode, Modifier, Plan, Run};
use tightrope::screens::{Launch, RunScreen};

fn calm() -> Level {
    Level {
        number: 1,
        from: "here",
        to: "there",
        floors: 3,
        steps: 10,
        instability: 0.0,
        drift: 0.0,
        sway: 0.0,
        sway_period: 4.0,
        gusts: None,
        pigeons: None,
    }
}

fn screen() -> RunScreen {
    let mut screen = RunScreen::new(
        Launch {
            mode: Mode::Training,
            seed: Some(7),
        },
        None,
    );
    let plan = Plan {
        mode: Mode::Training,
        levels: vec![calm()],
        lives: 3,
        modifier: Modifier::None,
    };
    *screen.run_mut() = Run::new(plan, Rng::seeded(7));
    screen
}

fn wire() -> Headless<Parlor> {
    let mut h = Headless::new(Default::default(), screen());
    h.app.ctx.set_uses_touch(true);
    h.frame(0.0);
    h.app.ctx.stop_speech();
    h.clear();
    h
}

#[test]
fn the_wire_takes_play_gestures() {
    assert_eq!(screen().touch_mode(), TouchMode::Play);
}

#[test]
fn a_flick_shifts_once_and_a_swipe_and_hold_adds_nothing() {
    let mut h = wire();
    let mut s = screen();
    let ctx = &mut h.app.ctx;
    s.enter(ctx);
    let before = s.run().vel;
    s.handle_input(
        ctx,
        &InputEvent::Gesture {
            gesture: Gesture::FLICK_RIGHT,
            repeat: false,
        },
    );
    let once = s.run().vel;
    assert!(once > before, "{before} to {once} in {:?}", s.run().phase);
    for _ in 0..3 {
        s.handle_input(
            ctx,
            &InputEvent::Gesture {
                gesture: Gesture::FLICK_RIGHT,
                repeat: true,
            },
        );
    }
    assert_eq!(s.run().vel, once);
}

#[test]
fn a_double_tap_steps_and_a_tap_reads_the_lean() {
    let mut h = wire();
    let mut s = screen();
    let ctx = &mut h.app.ctx;
    s.enter(ctx);
    s.update(ctx, 1.0);
    let gesture = |gesture| InputEvent::Gesture {
        gesture,
        repeat: false,
    };
    s.handle_input(ctx, &gesture(Gesture::DOUBLE_TAP));
    assert_eq!(s.run().pos, 1);
    h.clear();
    h.gesture(Gesture::TAP);
    assert!(!h.spoken().is_empty());
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = wire();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_ne!(h.app.top_name(), tightrope::screens::RUN_NAME);
}

#[test]
fn touch_help_names_gestures() {
    let h = wire();
    let help = screen().help(&h.app.ctx);
    for key in ["Space", "Escape", "Tab", "release between presses"] {
        assert!(!help.contains(key), "{key} in {help}");
    }
    assert!(
        help.contains("Flick left and flick right shift your weight once per flick"),
        "{help}"
    );
    assert!(help.contains("Double tap steps"), "{help}");
}
