//! Touch: a flick up pedals until a flick down, swipes and holds brake
//! and steer, taps hop and sprint, and the help names gestures.

use std::cell::RefCell;
use std::rc::Rc;

use freewheel::{Bike, Ride, HELP, ID};
use hearken::touch::{Gesture, TouchMode};
use hearken::{Ctx, Headless, InputEvent, State};
use parlor_core::help::{topics, topics_for};
use parlor_core::{Date, Parlor};

struct Observed(Rc<RefCell<Ride>>);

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

struct Base;

impl State<Parlor> for Base {
    fn name(&self) -> &'static str {
        "base"
    }
    fn help(&self, _: &Ctx<Parlor>) -> String {
        String::new()
    }
}

type Screen = Rc<RefCell<Ride>>;

/// A free ride on a touch screen, its countdown run out.
fn ride() -> (Headless<Parlor>, Screen) {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(Date::new(2026, 10, 6));
    h.app.ctx.set_uses_touch(true);
    parlor_core::menus::mark_tutorial_read(&mut h.app.ctx, ID);
    let s = Rc::new(RefCell::new(Ride::free_ride(Bike::Bmx, 3)));
    h.app.ctx.push(Observed(s.clone()));
    h.frame(0.0);
    run(&mut h, 4.0);
    assert!(s.borrow().rolling());
    (h, s)
}

/// `seconds` of riding, the voice quiet.
fn run(h: &mut Headless<Parlor>, seconds: f64) {
    for _ in 0..(seconds / 0.05) as usize {
        h.app.ctx.stop_speech();
        h.frame(0.05);
    }
}

fn speed(s: &Screen) -> f64 {
    s.borrow().world.rider.v
}

const KEY_WORDS: [&str; 10] = [
    "Space", "Escape", "Tab", "arrow", "F1", "F2", "Enter", "S:", "H:", "R:",
];

fn assert_no_keys(text: &str) {
    for word in KEY_WORDS {
        assert!(!text.contains(word), "{word:?} in touch text: {text}");
    }
}

#[test]
fn the_ride_takes_gestures_in_play() {
    let (h, s) = ride();
    assert_eq!(s.borrow().touch_mode(), TouchMode::Play);
    assert_eq!(h.app.top_name(), "freewheel_ride");
}

#[test]
fn a_flick_up_pedals_until_a_flick_down() {
    let (mut h, s) = ride();
    h.gesture(Gesture::FLICK_UP);
    run(&mut h, 3.0);
    assert!(s.borrow().world.rider.pedalling);
    let fast = speed(&s);
    assert!(fast > 2.0, "{fast}");
    h.clear();
    h.gesture(Gesture::FLICK_DOWN);
    assert_eq!(h.spoken(), ["Coasting."]);
    run(&mut h, 0.5);
    assert!(!s.borrow().world.rider.pedalling);
    assert!(speed(&s) > 1.0, "a flick down to coast does not brake");
}

#[test]
fn a_swipe_and_hold_down_brakes() {
    let (mut h, s) = ride();
    h.gesture(Gesture::FLICK_UP);
    run(&mut h, 3.0);
    h.gesture(Gesture::FLICK_DOWN);
    let before = speed(&s);
    h.stroke(1, (0.0, 60.0), 0.3, false);
    let mut braked = false;
    for _ in 0..40 {
        h.app.ctx.stop_speech();
        h.frame(0.05);
        braked |= s.borrow().world.rider.braking;
    }
    h.lift_stroke(1, (0.0, 60.0));
    assert!(braked);
    assert!(speed(&s) < before - 1.0, "{before} {}", speed(&s));
}

#[test]
fn flicks_and_holds_steer() {
    let (mut h, s) = ride();
    h.gesture(Gesture::FLICK_UP);
    run(&mut h, 3.0);
    let x = s.borrow().world.rider.x;
    h.gesture(Gesture::FLICK_LEFT);
    run(&mut h, 0.2);
    let after_flick = s.borrow().world.rider.x;
    assert_ne!(after_flick, x);
    h.stroke(1, (60.0, 0.0), 0.3, false);
    run(&mut h, 1.0);
    h.lift_stroke(1, (60.0, 0.0));
    let after_hold = s.borrow().world.rider.x;
    assert!(
        (after_hold - after_flick).abs() > (after_flick - x).abs(),
        "{x} {after_flick} {after_hold}"
    );
}

#[test]
fn a_triple_tap_sprints_and_a_double_tap_hops() {
    let (mut h, s) = ride();
    h.gesture(Gesture::FLICK_UP);
    run(&mut h, 3.0);
    h.gesture(Gesture::TRIPLE_TAP);
    run(&mut h, 0.2);
    assert!(s.borrow().world.rider.sprinting);
    h.clear();
    h.gesture(Gesture::TRIPLE_TAP);
    assert_eq!(h.spoken(), ["Sprint off."]);
    run(&mut h, 0.2);
    assert!(!s.borrow().world.rider.sprinting);
    h.gesture(Gesture::DOUBLE_TAP);
    run(&mut h, 0.1);
    assert!(s.borrow().world.rider.airborne());
}

#[test]
fn tap_and_two_finger_flicks_speak() {
    let (mut h, _) = ride();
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
fn a_two_finger_flick_down_pauses_and_lets_go_of_the_pedals() {
    let (mut h, s) = ride();
    h.gesture(Gesture::FLICK_UP);
    run(&mut h, 1.0);
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), "pause");
    h.gesture(Gesture::DOUBLE_TAP);
    assert_eq!(h.app.top_name(), "freewheel_ride");
    run(&mut h, 0.5);
    assert!(!s.borrow().world.rider.pedalling);
}

#[test]
fn f1_and_the_lessons_name_gestures() {
    let (h, s) = ride();
    let help = s.borrow().help(&h.app.ctx);
    assert!(help.starts_with("Flick up to pedal"), "{help}");
    assert_no_keys(&help);
    for n in 1..=5 {
        let page = freewheel::training::page(&h.app.ctx, n);
        let goal = freewheel::training::goal(&h.app.ctx, n);
        assert_no_keys(&page);
        assert_no_keys(&goal);
        assert!(!page.contains("Hold flick"), "{page}");
    }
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
        .any(|p| p.contains("Flick up: start pedalling")));
    assert_eq!(topics_for(&all, false).len(), touch.len());
}

#[test]
fn the_tutorial_coasts_on_flick_down() {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(Date::new(2026, 10, 6));
    h.app.ctx.set_uses_touch(true);
    let rides: Vec<_> = (1..=freewheel::training::LESSONS)
        .map(|n| freewheel::tutorial::ride(n, Bike::Bmx))
        .collect();
    let first = rides[0].clone();
    let lesson = freewheel::tutorial::lesson_on(&mut h.app.ctx, rides);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    run(&mut h, 4.0);
    // Pedal up to 20 km/h.
    h.gesture(Gesture::FLICK_UP);
    run(&mut h, 10.0);
    assert!(
        first.with(|r| r.world.rider.v >= 5.5),
        "rider did not reach 20 km/h: v={}, pedalling={}, spoken={:?}",
        first.with(|r| r.world.rider.v),
        first.with(|r| r.world.rider.pedalling),
        h.spoken()
    );
    // Flick down to coast; it must be accepted by lesson 1 and advance.
    h.clear();
    h.gesture(Gesture::FLICK_DOWN);
    assert!(
        h.spoken().iter().any(|s| s.contains("Coasting.")),
        "expected Coasting., got {:?}",
        h.spoken()
    );
    let mut advanced = false;
    for _ in 0..80 {
        h.app.ctx.stop_speech();
        h.frame(0.05);
        if h.spoken().iter().any(|s| s.contains("Passed.")) {
            advanced = true;
            break;
        }
    }
    assert!(
        advanced,
        "lesson 1 did not advance after coasting: v={}, passed={}, spoken={:?}",
        first.with(|r| r.world.rider.v),
        first.with(|r| r.passed),
        h.spoken()
    );
}
