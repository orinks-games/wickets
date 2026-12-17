//! The lake on a touch screen: the canoe by gesture, and help naming
//! gestures.

use hearken::touch::Gesture;
use hearken::{Ctx, Headless, State};
use lantern_lake::rules::Mode;
use lantern_lake::screens::{controls_text, Launch, RunScreen, RUN_NAME};
use parlor_core::help::{topics, topics_for};
use parlor_core::{Parlor, ParlorAction};

const KEY_NAMES: [&str; 6] = ["Space", "Escape", "F1", "Tab", "arrow", "Press S"];

struct Base;

impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _ctx: &Ctx<Parlor>) -> String {
        String::new()
    }
}

fn pond() -> Headless<Parlor> {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.set_uses_touch(true);
    let launch = Launch {
        mode: Mode::Pond,
        seed: Some(7),
    };
    h.app.ctx.push(RunScreen::new(launch, None));
    h.frame(0.0);
    h
}

fn status(h: &Headless<Parlor>) -> String {
    h.app.top_lines().join(" ")
}

fn no_keys(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key} in {text:?}");
    }
}

fn wait(h: &mut Headless<Parlor>, secs: f64) {
    for _ in 0..(secs * 60.0) as usize {
        h.frame(1.0 / 60.0);
    }
}

#[test]
fn a_swipe_and_hold_keeps_turning() {
    let mut h = pond();
    let start = status(&h);
    assert!(start.contains("You face north"), "{start}");
    h.stroke(1, (60.0, 0.0), 0.3, false);
    wait(&mut h, 3.0);
    h.lift_stroke(1, (60.0, 0.0));
    let turned = status(&h);
    assert!(!turned.contains("You face north"), "{turned}");
}

#[test]
fn a_flick_up_paddles() {
    let mut h = pond();
    h.gesture(Gesture::FLICK_UP);
    wait(&mut h, 0.2);
    let now = status(&h);
    assert!(!now.contains(", still."), "{now}");
}

#[test]
fn taps_and_two_finger_flicks_speak() {
    let mut h = pond();
    for g in [
        Gesture::DOUBLE_TAP,
        Gesture::TAP,
        Gesture::TWO_FINGER_FLICK_LEFT,
        Gesture::TWO_FINGER_FLICK_RIGHT,
    ] {
        h.clear();
        h.gesture(g);
        assert!(!h.spoken().is_empty(), "{g:?} said nothing");
    }
}

#[test]
fn a_triple_tap_asks_to_head_home() {
    let mut h = pond();
    h.gesture(Gesture::TRIPLE_TAP);
    assert_ne!(h.app.top_name(), RUN_NAME);
    assert!(
        h.spoken().iter().any(|l| l.contains("Head home")),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = pond();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_ne!(h.app.top_name(), RUN_NAME);
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = pond();
    let text = controls_text(&h.app.ctx);
    assert!(text.contains("swipe and hold to keep turning"), "{text}");
    no_keys(&text);
    for line in h.spoken() {
        no_keys(&line);
    }
    let help = topics_for(&topics(lantern_lake::HELP), true);
    assert!(help.iter().any(|t| t.title == "Controls"));
    for t in &help {
        no_keys(&t.pages.join(" "));
    }
}

#[test]
fn the_tutorial_names_gestures_on_a_touch_screen() {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.set_uses_touch(true);
    let lesson = lantern_lake::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    let said = h.spoken().join(" ");
    assert!(said.contains("Swipe up and hold"), "{said}");
    no_keys(&said);
    h.gesture(Gesture::FLICK_UP);
    for _ in 0..200 {
        h.frame(0.05);
        if h.spoken()
            .iter()
            .any(|l| l.contains("swipe and hold to keep turning"))
        {
            return;
        }
        h.gesture(Gesture::FLICK_UP);
    }
    panic!("no turning step: {:?}", h.spoken());
}

#[test]
fn a_hold_assigned_to_someone_else_is_never_taught_as_steering() {
    let mut h = pond();
    let ctx = &mut h.app.ctx;
    ctx.bindings
        .set_gesture(ParlorAction::Primary, Gesture::HOLD_LEFT);
    assert_eq!(
        ctx.bindings.gesture_action_for(Gesture::HOLD_LEFT),
        Some(ParlorAction::Primary)
    );
    assert_eq!(
        ctx.bindings.gesture_action_for(Gesture::FLICK_LEFT),
        Some(ParlorAction::Left)
    );
    assert!(!parlor_core::actions::default_touch_lr(ctx));
    let turn = lantern_lake::screens::keys(ctx).turn_around;
    assert_eq!(turn, "flick left or swipe right and hold");
    let lesson = lantern_lake::tutorial::lesson(ctx)
        .prompts()
        .join(" ")
        .to_lowercase();
    for line in [controls_text(ctx).to_lowercase(), lesson] {
        assert!(!line.contains("swipe and hold to keep turning"), "{line}");
        assert!(line.contains(&turn), "{line}");
    }
    ctx.bindings.reset_gestures();
    assert!(parlor_core::actions::default_touch_lr(ctx));
}

#[test]
fn paddling_follows_the_hold_and_falls_back_to_strokes() {
    let mut h = pond();
    let ctx = &mut h.app.ctx;
    ctx.bindings
        .set_gesture(ParlorAction::Up, Gesture::TOUCH_AND_HOLD);
    for line in [
        controls_text(ctx),
        lantern_lake::tutorial::lesson(ctx).prompts().join(" "),
    ] {
        let line = line.to_lowercase();
        assert!(line.contains("touch and hold"), "{line}");
        assert!(!line.contains("swipe up and hold"), "{line}");
    }
    ctx.bindings.reset_gestures();
    ctx.bindings
        .set_gesture(ParlorAction::Hint, Gesture::HOLD_UP);
    for line in [
        controls_text(ctx),
        lantern_lake::tutorial::lesson(ctx).prompts().join(" "),
    ] {
        let line = line.to_lowercase();
        assert!(line.contains("repeat the stroke"), "{line}");
        assert!(!line.contains("swipe up and hold to keep"), "{line}");
    }
}
