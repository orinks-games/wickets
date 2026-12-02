//! Gestures on a touch screen: each part plays from the gestures it names.
use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, InputEvent, State};
use parlor_core::{Date, Parlor};
use std::cell::RefCell;
use std::rc::Rc;
use winter_wonderland::desk_run::HOLD_TO_WRAP;
use winter_wonderland::touch::WRAP_GESTURE;
use winter_wonderland::{set_seed, DeskRun, Mode, SortRun};

/// A play screen the test can read while it runs.
struct Watched<S>(Rc<RefCell<S>>);
impl<S: State<Parlor>> State<Parlor> for Watched<S> {
    fn name(&self) -> &'static str {
        "winter_wonderland_watched"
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

fn on_touch<S: State<Parlor> + 'static>(screen: S) -> (Headless<Parlor>, Rc<RefCell<S>>) {
    set_seed(Some(31));
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(Date::new(2026, 10, 16));
    h.app.ctx.set_uses_touch(true);
    let s = Rc::new(RefCell::new(screen));
    h.app.ctx.push(Watched(s.clone()));
    h.frame(0.0);
    (h, s)
}

fn frames(h: &mut Headless<Parlor>, seconds: f64) {
    let mut t = 0.0;
    while t < seconds {
        h.frame(0.05);
        t += 0.05;
    }
}

#[test]
fn a_double_tap_starts_the_belt_and_a_flick_sends_the_gift() {
    let (mut h, s) = on_touch(SortRun::new(Mode::Free, 1));
    assert!(!s.borrow().playing());
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(s.borrow().playing(), "{:?}", h.spoken());
    frames(&mut h, 3.0);
    h.gesture(Gesture::DOUBLE_TAP);
    let before = h.spoken().len();
    h.gesture(Gesture::FLICK_LEFT);
    frames(&mut h, 0.5);
    assert!(h.spoken().len() > before, "{:?}", h.spoken());
}

#[test]
fn touch_and_hold_wraps_and_an_early_lift_stops_it() {
    let (mut h, s) = on_touch(DeskRun::new(Mode::Free, 1));
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(s.borrow().playing(), "{:?}", h.spoken());
    h.app.ctx.stop_speech();
    h.gesture(WRAP_GESTURE);
    frames(&mut h, HOLD_TO_WRAP + 0.2);
    h.lift(WRAP_GESTURE);
    h.frame(0.05);
    assert!(
        h.spoken()
            .iter()
            .any(|l| l.starts_with("Wrapping stopped.")),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn touch_help_names_gestures_not_keys() {
    let (mut h, s) = on_touch(DeskRun::new(Mode::Free, 1));
    let briefing = s.borrow().help(&h.app.ctx);
    assert!(
        briefing.contains("two-finger flick down pauses"),
        "{briefing}"
    );
    h.gesture(Gesture::DOUBLE_TAP);
    let help = s.borrow().help(&h.app.ctx);
    assert!(help.contains("Touch and hold to wrap"), "{help}");
    for key in ["Space", "Escape", "F1", "arrow"] {
        assert!(!help.contains(key), "{key} in {help}");
    }
    let sort = SortRun::new(Mode::Free, 1).help(&h.app.ctx);
    for key in ["Space", "Escape", "F1", "arrow"] {
        assert!(!sort.contains(key), "{key} in {sort}");
    }
}
