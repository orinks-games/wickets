//! The trail on a touch screen: walking, answering and the special walks
//! by gesture, and help naming gestures.

use birdsong_trail::count::COUNT_NAME;
use birdsong_trail::rules::{Count, CountPhase, Flock};
use birdsong_trail::walk::WALK_NAME;
use birdsong_trail::{CountScreen, WalkScreen};
use hearken::touch::Gesture;
use hearken::{Ctx, Headless, State};
use parlor_core::help::{topics, topics_for};
use parlor_core::{Parlor, Rng};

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

fn open(screen: impl State<Parlor> + 'static) -> Headless<Parlor> {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.set_uses_touch(true);
    h.app.ctx.push(screen);
    h.frame(0.0);
    h
}

fn line(h: &Headless<Parlor>, start: &str) -> String {
    h.app
        .top_lines()
        .into_iter()
        .find(|l| l.starts_with(start) || l.contains(start))
        .unwrap_or_default()
}

fn wait(h: &mut Headless<Parlor>, secs: f64) {
    for _ in 0..(secs * 60.0) as usize {
        h.frame(1.0 / 60.0);
    }
}

fn no_keys(text: &str) {
    for key in KEY_NAMES {
        assert!(!text.contains(key), "{key} in {text:?}");
    }
}

#[test]
fn flicks_step_and_turn() {
    let mut h = open(WalkScreen::practice());
    let start = line(&h, "walked up the trail");
    h.gesture(Gesture::FLICK_UP);
    wait(&mut h, 0.5);
    assert_ne!(line(&h, "walked up the trail"), start);
    h.clear();
    h.gesture(Gesture::FLICK_RIGHT);
    assert_eq!(line(&h, "Facing"), "Facing: north-east");
}

#[test]
fn a_swipe_up_and_hold_keeps_walking() {
    let mut h = open(Base);
    let walk = WalkScreen::trail(&mut h.app.ctx, birdsong_trail::Trail::Meadow);
    h.app.ctx.push(walk);
    h.frame(0.0);
    h.gesture(Gesture::FLICK_UP);
    wait(&mut h, 0.5);
    let one = line(&h, "walked up the trail");
    h.stroke(1, (0.0, -60.0), 0.3, false);
    wait(&mut h, 1.5);
    h.lift_stroke(1, (0.0, -60.0));
    let num = |l: &str| l.rsplit(' ').next().unwrap().parse::<f64>().unwrap();
    let held = line(&h, "walked up the trail");
    assert!(num(&held) > num(&one) + 1.0, "{one} then {held}");
}

#[test]
fn a_double_tap_names_the_birds_and_taps_report() {
    let mut h = open(WalkScreen::practice());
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
fn a_triple_tap_twice_heads_home() {
    let mut h = open(WalkScreen::practice());
    h.clear();
    h.gesture(Gesture::TRIPLE_TAP);
    let said = h.spoken().join(" ");
    assert!(said.contains("Head home? Triple tap again"), "{said}");
    no_keys(&said);
    h.gesture(Gesture::TRIPLE_TAP);
    assert!(
        h.spoken().iter().any(|l| l.contains("Heading home")),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn a_two_finger_flick_down_pauses() {
    let mut h = open(WalkScreen::practice());
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_ne!(h.app.top_name(), WALK_NAME);
}

#[test]
fn the_count_takes_flicks_and_a_double_tap() {
    let mut rng = Rng::seeded(3);
    let species = &birdsong_trail::birds::ALL[0];
    let mut count = Count::new(vec![Flock::new(species, 3, &mut rng)], true);
    count.phase = CountPhase::Asking;
    let mut h = open(CountScreen::new(count));
    assert_eq!(h.app.top_name(), COUNT_NAME);
    h.clear();
    h.gesture(Gesture::FLICK_UP);
    h.gesture(Gesture::FLICK_UP);
    assert!(h.spoken().iter().any(|l| l == "3."), "{:?}", h.spoken());
    h.clear();
    h.gesture(Gesture::DOUBLE_TAP);
    assert!(
        h.spoken().iter().any(|l| l.contains("exactly right")),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn help_names_gestures_on_a_touch_screen() {
    let h = open(WalkScreen::practice());
    for text in [
        WalkScreen::controls(&h.app.ctx),
        CountScreen::controls(&h.app.ctx),
        birdsong_trail::ChorusScreen::controls(&h.app.ctx),
    ] {
        no_keys(&text);
        assert!(text.contains("flick") || text.contains("tap"), "{text}");
    }
    for l in h.spoken() {
        no_keys(&l);
    }
    let help = topics_for(&topics(birdsong_trail::HELP), true);
    assert!(help.iter().any(|t| t.title == "Controls"));
    for t in help.iter().filter(|t| t.title != "Challenges") {
        no_keys(&t.pages.join(" "));
    }
}

#[test]
fn the_tutorial_names_gestures_on_a_touch_screen() {
    let mut h = open(WalkScreen::practice());
    let glade = birdsong_trail::tutorial::glade();
    let lesson = birdsong_trail::tutorial::lesson_on(&mut h.app.ctx, glade);
    h.app.ctx.push(lesson);
    h.frame(0.0);
    for l in h.spoken() {
        no_keys(&l);
    }
}
