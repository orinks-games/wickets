//! Touch: the lane's gestures stand, aim, swing and pause, and the help
//! names gestures on a touch screen.

use std::cell::RefCell;
use std::rc::Rc;

use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, InputEvent, State};
use midnight_lanes::{Bowl, Mode, HELP};
use parlor_core::help::{topics, topics_for};
use parlor_core::Parlor;

struct Base;

impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _ctx: &Ctx<Parlor>) -> String {
        String::new()
    }
}

struct Observed(Rc<RefCell<Bowl>>);

impl State<Parlor> for Observed {
    fn name(&self) -> &'static str {
        self.0.borrow().name()
    }
    fn touch_mode(&self) -> TouchMode {
        self.0.borrow().touch_mode()
    }
    fn enter(&mut self, ctx: &mut Ctx<Parlor>) {
        self.0.borrow_mut().enter(ctx);
    }
    fn resume(&mut self, ctx: &mut Ctx<Parlor>) {
        self.0.borrow_mut().resume(ctx);
    }
    fn exit(&mut self, ctx: &mut Ctx<Parlor>) {
        self.0.borrow_mut().exit(ctx);
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Parlor>, event: &InputEvent) {
        self.0.borrow_mut().handle_input(ctx, event);
    }
    fn update(&mut self, ctx: &mut Ctx<Parlor>, dt: f64) {
        self.0.borrow_mut().update(ctx, dt);
    }
    fn help(&self, ctx: &Ctx<Parlor>) -> String {
        self.0.borrow().help(ctx)
    }
}

fn lane() -> (Headless<Parlor>, Rc<RefCell<Bowl>>) {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.set_uses_touch(true);
    let bowl = Rc::new(RefCell::new(Bowl::with_seed(Mode::Game, 42)));
    h.app.ctx.push(Observed(Rc::clone(&bowl)));
    h.frame(0.0);
    (h, bowl)
}

/// Words that name a key, which touch text never says.
const KEY_WORDS: [&str; 9] = [
    "Space", "Escape", "Tab", "arrow", "F1", "F2", "Enter", "S:", "H:",
];

fn assert_no_keys(text: &str) {
    for word in KEY_WORDS {
        assert!(!text.contains(word), "{word:?} in touch text: {text}");
    }
}

#[test]
fn the_lane_takes_gestures_in_play() {
    let (h, bowl) = lane();
    assert_eq!(bowl.borrow().touch_mode(), TouchMode::Play);
    assert_eq!(h.app.top_name(), "midnight_lanes_play");
}

#[test]
fn flicks_step_and_turn() {
    let (mut h, bowl) = lane();
    let (stand, aim) = {
        let b = bowl.borrow();
        (b.session.stand, b.session.aim)
    };
    h.gesture(Gesture::FLICK_RIGHT);
    h.gesture(Gesture::FLICK_RIGHT);
    h.gesture(Gesture::FLICK_LEFT);
    assert_eq!(bowl.borrow().session.stand, stand + 1);
    h.gesture(Gesture::FLICK_UP);
    assert_eq!(bowl.borrow().session.aim, aim + 1);
    h.gesture(Gesture::FLICK_DOWN);
    h.gesture(Gesture::FLICK_DOWN);
    assert_eq!(bowl.borrow().session.aim, aim - 1);
}

#[test]
fn a_swipe_and_hold_keeps_stepping() {
    let (mut h, bowl) = lane();
    let stand = bowl.borrow().session.stand;
    h.gesture(Gesture::HOLD_LEFT);
    for _ in 0..3 {
        h.frame(0.2);
        h.send(InputEvent::Gesture {
            gesture: Gesture::HOLD_LEFT,
            repeat: true,
        });
    }
    h.lift(Gesture::HOLD_LEFT);
    assert!(bowl.borrow().session.stand < stand - 1);
}

#[test]
fn double_tap_swings_and_releases() {
    let (mut h, bowl) = lane();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(bowl.borrow().session.swing_time().is_some());
    h.frame(0.5);
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(bowl.borrow().session.swing_time().is_none());
    assert!(bowl.borrow().session.throw.is_some());
}

#[test]
fn tap_and_two_finger_flicks_speak() {
    let (mut h, _) = lane();
    h.clear();
    h.gesture(Gesture::TAP);
    assert!(!h.spoken().is_empty(), "tap gave no status");
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_RIGHT);
    assert!(
        h.spoken().iter().any(|l| l.contains("board")),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let (mut h, _) = lane();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn the_opening_and_f1_name_gestures() {
    let (h, bowl) = lane();
    let opening = h.spoken().join(" ");
    assert!(opening.contains("Double tap"), "{opening}");
    assert_no_keys(&opening);
    let help = bowl.borrow().help(&h.app.ctx);
    assert!(help.contains("Double tap starts the swing"), "{help}");
    assert!(help.contains("two-finger flick down pauses"), "{help}");
    assert_no_keys(&help);
}

#[test]
fn touch_help_names_gestures() {
    let all = topics(HELP);
    for topic in topics_for(&all, true) {
        for page in &topic.pages {
            assert_no_keys(page);
        }
    }
    let touch = topics_for(&all, true);
    let controls = touch.iter().find(|t| t.title == "Controls").unwrap();
    assert!(controls.pages.iter().any(|p| p.starts_with("Double tap:")));
    assert_eq!(topics_for(&all, false).len(), touch.len());
}
