//! Sonar Dive on a touch screen: a flick turns the sub one hour of the
//! clock, a double tap pings, and help names gestures.
use std::cell::RefCell;
use std::rc::Rc;

use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, InputEvent, State};
use parlor_core::{Parlor, Rng};
use sonar_dive::rules::{wrap, Expedition};
use sonar_dive::screens::{DiveScreen, Mode};

struct Watched(Rc<RefCell<DiveScreen>>);
impl State<Parlor> for Watched {
    fn name(&self) -> &'static str {
        "sonar_dive_watched"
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

fn screen() -> DiveScreen {
    let exp = Expedition::new(sonar_dive::config_for(Mode::Expedition), Rng::seeded(1));
    DiveScreen::new(exp, Mode::Expedition, None)
}

fn dive() -> (Headless<Parlor>, Rc<RefCell<DiveScreen>>) {
    let s = Rc::new(RefCell::new(screen()));
    let mut h = Headless::new(Default::default(), Watched(s.clone()));
    h.app.ctx.set_uses_touch(true);
    h.frame(0.0);
    h.app.ctx.stop_speech();
    h.clear();
    (h, s)
}

fn heading(s: &Rc<RefCell<DiveScreen>>) -> f32 {
    s.borrow().expedition().expect("diving").dive.heading
}

fn run(h: &mut Headless<Parlor>, secs: f64) {
    for _ in 0..(secs / 0.05) as usize {
        h.app.ctx.stop_speech();
        h.frame(0.05);
    }
}

#[test]
fn the_dive_takes_play_gestures() {
    assert_eq!(screen().touch_mode(), TouchMode::Play);
}

#[test]
fn a_flick_turns_one_hour_of_the_clock() {
    let (mut h, s) = dive();
    let start = heading(&s);
    h.gesture(Gesture::FLICK_RIGHT);
    run(&mut h, 1.0);
    let turned = wrap(heading(&s) - start);
    assert!((turned - 30.0).abs() < 4.0, "turned {turned}");
    let start = heading(&s);
    h.gesture(Gesture::FLICK_LEFT);
    run(&mut h, 1.0);
    let turned = wrap(start - heading(&s));
    assert!((turned - 30.0).abs() < 4.0, "turned {turned}");
}

#[test]
fn a_swipe_and_hold_keeps_turning_while_it_repeats() {
    let (mut h, s) = dive();
    let start = heading(&s);
    h.gesture(Gesture::HOLD_RIGHT);
    for _ in 0..5 {
        run(&mut h, 0.2);
        h.send(InputEvent::Gesture {
            gesture: Gesture::HOLD_RIGHT,
            repeat: true,
        });
    }
    h.lift(Gesture::HOLD_RIGHT);
    run(&mut h, 1.0);
    let turned = wrap(heading(&s) - start);
    assert!(turned > 60.0, "turned {turned}");
}

#[test]
fn a_double_tap_pings() {
    let (mut h, s) = dive();
    let pings = s.borrow().expedition().expect("diving").dive.pings;
    h.gesture(Gesture::DOUBLE_TAP);
    assert_eq!(
        s.borrow().expedition().expect("diving").dive.pings,
        pings + 1
    );
}

#[test]
fn touch_help_names_gestures() {
    let (h, _) = dive();
    let help = screen().help(&h.app.ctx);
    for key in ["Space", "Escape", "arrow", "Tab"] {
        assert!(!help.contains(key), "{key} in {help}");
    }
    assert!(help.contains("Double tap pings sonar."), "{help}");
    assert!(help.contains("swipe right and hold to turn."), "{help}");
}
