//! Touch: the pantry's gestures move, sniff, freeze and pause, and the
//! help names gestures on a touch screen.

use std::cell::RefCell;
use std::rc::Rc;

use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, InputEvent, State};
use pantry_mouse::{rules, Mode, Play, HELP, ID};
use parlor_core::help::{topics, topics_for};
use parlor_core::{Date, Parlor};

struct Base;

impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _: &Ctx<Parlor>) -> String {
        String::new()
    }
}

struct Observed(Rc<RefCell<Play>>);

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

fn pantry() -> (Headless<Parlor>, Rc<RefCell<Play>>) {
    rules::fix_seed(Some(11));
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(Date::new(2026, 10, 6));
    h.app.ctx.set_uses_touch(true);
    parlor_core::menus::mark_tutorial_read(&mut h.app.ctx, ID);
    let play = Rc::new(RefCell::new(Play::with_seed(Mode::Practice, 11)));
    h.app.ctx.push(Observed(Rc::clone(&play)));
    h.frame(0.0);
    (h, play)
}

const KEY_WORDS: [&str; 9] = [
    "Space", "Escape", "Tab", "arrow", "F1", "F2", "Enter", "S:", "H:",
];

fn assert_no_keys(text: &str) {
    for word in KEY_WORDS {
        assert!(!text.contains(word), "{word:?} in touch text: {text}");
    }
}

#[test]
fn the_pantry_takes_gestures_in_play() {
    let (h, play) = pantry();
    assert_eq!(play.borrow().touch_mode(), TouchMode::Play);
    assert_eq!(h.app.top_name(), "pantry_mouse_play");
}

#[test]
fn flicks_move_the_mouse() {
    let (mut h, play) = pantry();
    let start = play.borrow().run.mouse;
    let mut moved = false;
    for gesture in [
        Gesture::FLICK_UP,
        Gesture::FLICK_DOWN,
        Gesture::FLICK_LEFT,
        Gesture::FLICK_RIGHT,
    ] {
        h.gesture(gesture);
        moved |= play.borrow().run.mouse != start;
    }
    assert!(moved, "no flick moved the mouse");
}

#[test]
fn a_swipe_and_hold_keeps_moving() {
    let (mut h, play) = pantry();
    for travel in [(0.0, -60.0), (0.0, 60.0), (-60.0, 0.0), (60.0, 0.0)] {
        h.stroke(1, travel, 0.3, false);
        h.frame(0.6);
        let first = play.borrow().run.mouse;
        for _ in 0..60 {
            h.frame(1.0 / 60.0);
        }
        let after = play.borrow().run.mouse;
        h.lift_stroke(1, travel);
        if after != first {
            return;
        }
    }
    panic!("no swipe and hold kept the mouse moving");
}

#[test]
fn double_tap_sniffs_and_triple_tap_freezes() {
    let (mut h, play) = pantry();
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(
        h.spoken().iter().any(|l| l.contains("crumb")),
        "{:?}",
        h.spoken()
    );
    let freezes = play.borrow().run.freezes;
    h.gesture(Gesture::TRIPLE_TAP);
    assert_eq!(play.borrow().run.freezes, freezes - 1);
}

#[test]
fn tap_and_two_finger_flicks_speak() {
    let (mut h, _) = pantry();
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
    let (mut h, _) = pantry();
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
}

#[test]
fn the_opening_and_f1_name_gestures() {
    let (h, play) = pantry();
    let opening = h.spoken().join(" ");
    assert!(opening.contains("A flick moves one cell"), "{opening}");
    assert_no_keys(&opening);
    let help = play.borrow().help(&h.app.ctx);
    assert!(help.contains("Double tap sniffs"), "{help}");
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
    assert!(controls.pages.iter().any(|p| p.starts_with("Double tap:")));
    assert_eq!(topics_for(&all, false).len(), touch.len());
}
