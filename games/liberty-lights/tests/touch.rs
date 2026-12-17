//! Liberty Lights by gesture, as on a phone with no keyboard.

use hearken::touch::Gesture;
use hearken::{Ctx, Headless, State};
use liberty_lights::rules::{self, Kind, Launch, Pos};
use liberty_lights::show::{Mode, Show};
use liberty_lights::{tutorial, Range, HELP, ID};
use parlor_core::{menus, Parlor};

struct Base;

impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _ctx: &Ctx<Parlor>) -> String {
        String::new()
    }
}

fn phone() -> Headless<Parlor> {
    rules::fix_seed(Some(4));
    let mut h = Headless::new(Default::default(), Base);
    menus::mark_tutorial_read(&mut h.app.ctx, ID);
    h.app.ctx.set_uses_touch(true);
    h.clear();
    h
}

fn spoke(h: &Headless<Parlor>, part: &str) -> bool {
    h.spoken().iter().any(|l| l.contains(part))
}

fn last(h: &Headless<Parlor>) -> String {
    h.spoken().last().cloned().unwrap_or_default()
}

fn frames(h: &mut Headless<Parlor>, seconds: f64) {
    for _ in 0..(seconds * 100.0).round() as u32 {
        h.frame(0.01);
    }
}

/// A one-boom show at level 1, played through to the player's turn.
fn turn(h: &mut Headless<Parlor>) {
    let show = vec![Launch::new(Kind::Boom, Pos::Center, 1000)];
    h.app
        .ctx
        .push(Show::with_show(Mode::Level { level: 1, total: 0 }, show));
    h.frame(0.0);
    h.gesture(Gesture::DOUBLE_TAP);
    for _ in 0..1000 {
        if spoke(h, "Your turn.") {
            return;
        }
        h.frame(0.05);
    }
    panic!("the show never handed over: {:?}", h.spoken());
}

#[test]
fn the_tutorial_runs_on_gestures() {
    let mut h = phone();
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let sky = tutorial::sky_with(std::rc::Rc::clone(&done));
    let lesson = tutorial::lesson_on(&mut h.app.ctx, sky.clone(), done);
    assert!(
        lesson.prompts()[1].starts_with("Double tap for your own count-in"),
        "{:?}",
        lesson.prompts()
    );
    for prompt in lesson.prompts() {
        for key in ["Press ", "Enter", "Space", "Tab", "Backspace"] {
            assert!(!prompt.contains(key), "{key:?} in touch prompt: {prompt}");
        }
    }
    h.app.ctx.push(lesson);
    h.frame(0.0);
    h.gesture(Gesture::DOUBLE_TAP);
    frames(&mut h, 5.0);
    assert!(
        spoke(&h, "Double tap for your own count-in"),
        "{:?}",
        h.spoken()
    );
    h.gesture(Gesture::TOUCH_AND_HOLD);
    assert_eq!(last(&h), "Launch the boom first, with double tap.");
    h.gesture(Gesture::DOUBLE_TAP);
    frames(&mut h, 2.5);
    h.gesture(Gesture::FLICK_RIGHT);
    // A double tap is reported once the wait for a third tap is over.
    frames(&mut h, 0.28);
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(
        spoke(&h, "Boom launched, perfect timing."),
        "{:?}",
        h.spoken()
    );
    assert_eq!(sky.with(|s| s.round.launches[0].pos), Pos::Right);

    // Choose and launch each remaining firework by flicking down and double tapping.
    for expected in ["Crackle.", "Whistle.", "Sparkle."] {
        h.clear();
        h.gesture(Gesture::FLICK_DOWN);
        assert_eq!(last(&h), expected, "wheel did not move to {expected}");
        h.gesture(Gesture::DOUBLE_TAP);
    }
    assert!(
        spoke(&h, "Touch and hold when you are done launching."),
        "{:?}",
        h.spoken()
    );
    h.gesture(Gesture::TOUCH_AND_HOLD);
    assert!(
        spoke(&h, "Tutorial done."),
        "expected tutorial to finish, got {:?}",
        h.spoken()
    );
}

#[test]
fn a_show_takes_back_and_finishes_by_gesture() {
    let mut h = phone();
    turn(&mut h);
    h.gesture(Gesture::DOUBLE_TAP);
    frames(&mut h, 2.0);
    h.gesture(Gesture::FLICK_UP);
    assert_eq!(last(&h), "Finish the show and score it.");
    h.gesture(Gesture::FLICK_DOWN);
    assert_eq!(last(&h), "Boom.");
    h.gesture(Gesture::DOUBLE_TAP);
    h.gesture(Gesture::THREE_FINGER_TAP);
    assert_eq!(last(&h), "Last firework removed: boom.");
    h.gesture(Gesture::DOUBLE_TAP);
    h.gesture(Gesture::TOUCH_AND_HOLD);
    assert_eq!(h.app.top_name(), "results");
}

#[test]
fn a_flick_aims_only_the_next_launch() {
    let mut h = phone();
    h.app.ctx.push(Range::new());
    h.frame(0.0);
    h.clear();
    h.gesture(Gesture::FLICK_LEFT);
    assert_eq!(last(&h), "Aiming left.");
    h.gesture(Gesture::DOUBLE_TAP);
    h.gesture(Gesture::DOUBLE_TAP);
    let launches: Vec<_> = h
        .spoken()
        .into_iter()
        .filter(|l| l.starts_with("Boom"))
        .collect();
    assert_eq!(launches.len(), 2, "{:?}", h.spoken());
    assert!(launches[0].contains("left"), "{launches:?}");
    assert!(!launches[1].contains("left"), "{launches:?}");
}

#[test]
fn touch_help_names_gestures_not_keys() {
    let mut h = phone();
    turn(&mut h);
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_UP);
    let help = h.spoken().join(" ");
    assert!(help.contains("Double tap counts in"), "{help}");
    let topic = HELP
        .split("## Controls on a touch screen")
        .nth(1)
        .and_then(|t| t.split("\n## ").next())
        .unwrap();
    for key in ["Space", "Enter", "Backspace", "Escape", "F1", "Tab"] {
        assert!(!topic.contains(key), "{key} in {topic}");
        assert!(!help.contains(key), "{key} in {help}");
    }
}
