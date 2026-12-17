//! Gestures on a touch screen: moving, picking up, putting back and the
//! jumps, with help that names gestures.
use fireside_patience::play::{PlayScreen, FIRST_GESTURE, LAST_GESTURE, UNDO_GESTURE};
use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, InputEvent, State};
use parlor_core::Parlor;
use std::cell::RefCell;
use std::rc::Rc;

/// The deal, readable by the test while it runs.
struct Watched(Rc<RefCell<PlayScreen>>);
impl State<Parlor> for Watched {
    fn name(&self) -> &'static str {
        "fireside_patience_watched"
    }
    fn touch_mode(&self) -> TouchMode {
        self.0.borrow().touch_mode()
    }
    fn enter(&mut self, ctx: &mut Ctx<Parlor>) {
        self.0.borrow_mut().enter(ctx);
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
struct Base;
impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _: &Ctx<Parlor>) -> String {
        String::new()
    }
}

fn on_touch() -> (Headless<Parlor>, Rc<RefCell<PlayScreen>>) {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.set_uses_touch(true);
    let s = Rc::new(RefCell::new(PlayScreen::new()));
    h.app.ctx.push(Watched(s.clone()));
    h.frame(0.0);
    (h, s)
}

#[test]
fn flicks_move_and_three_finger_flicks_jump() {
    let (mut h, s) = on_touch();
    assert_eq!(s.borrow().cursor, 0);
    h.gesture(Gesture::FLICK_RIGHT);
    assert_eq!(s.borrow().cursor, 1, "{:?}", h.spoken());
    h.gesture(LAST_GESTURE);
    let last = s.borrow().cursor;
    assert!(last > 1, "{:?}", h.spoken());
    h.gesture(Gesture::FLICK_LEFT);
    assert_eq!(s.borrow().cursor, last - 1);
    h.gesture(FIRST_GESTURE);
    assert_eq!(s.borrow().cursor, 0);
}

#[test]
fn double_tap_picks_up_and_three_finger_tap_puts_back() {
    let (mut h, s) = on_touch();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(s.borrow().held.is_some(), "{:?}", h.spoken());
    assert!(
        h.spoken()
            .iter()
            .any(|l| l.contains("three-finger tap puts")),
        "{:?}",
        h.spoken()
    );
    h.gesture(UNDO_GESTURE);
    assert!(s.borrow().held.is_none(), "{:?}", h.spoken());
}

#[test]
fn touch_help_names_gestures_not_keys() {
    let (h, s) = on_touch();
    let help = s.borrow().help(&h.app.ctx);
    assert!(help.contains("three-finger tap undoes"), "{help}");
    for key in ["Backspace", "Home", "Escape", "F1", "Space", "Tab"] {
        assert!(!help.contains(key), "{key} in {help}");
    }
    for line in [
        "Backspace undoes your last move, as often as you like. Press it now.",
        "You cannot win from here. Backspace undoes a move.",
        "That is every key. Finish the deal. F1 repeats the next move, and Escape leaves the tutorial.",
        "Tap reads each place's top card. Press it now.",
    ] {
        let rewritten = fireside_patience::play::touch_words(&h.app.ctx, line.to_string());
        for key in ["Backspace", "F1", "Escape", "Press it now.", "every key"] {
            assert!(!rewritten.contains(key), "{key} in {rewritten}");
        }
    }
}
