//! The tutorial: four short lessons on the practice pad, with endless
//! fuel, ending in one guided landing.
//!
//! 1. The fall: start the descent and hear the tone climb.
//! 2. The engine: hold it down to the safe speed, then let go.
//! 3. The hint: ask when to burn.
//! 4. The landing: the lesson says when to burn and when to let go, and
//!    after a crash, what to change.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::play::{engine_hold, Descent, Mode};
use crate::rules::{advice, speed_words, Advice, Band, Outcome, SURVEY};
use crate::ID;

/// The falling speed that ends lesson 1: well past the safe speed, so the
/// tone has climbed.
pub const FAST: f64 = 8.0;

/// Below this share of the safe speed, a burn has done its work: the
/// landing lesson says to let go.
pub const EASED: f64 = 0.7;

/// Metres between call-outs in the tutorial: fewer than the practice
/// pad's, so the lessons' lines are heard.
pub const CALL_EVERY: u32 = 50;

/// The practice pad. A crash there starts over from the top by itself.
pub fn pad() -> Live<Descent> {
    let mut d = Descent::new(Mode::Practice);
    d.flight.set_call_every(CALL_EVERY);
    // Too fast waits for a lesson's line instead of cutting it off.
    d.lesson_says.insert("prompts");
    Live::new(d)
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, pad())
}

/// What the landing lesson has said on this descent.
#[derive(Default)]
struct Coach {
    burn: bool,
    /// The player held the engine after the Burn now call.
    burned: bool,
    ease: bool,
    /// Let go has been called on this burn: said again on the next.
    let_go: bool,
    crash: bool,
}

/// The tutorial on `pad`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, pad: Live<Descent>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (p, t, s, h) = (
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );
    let hold = engine_hold(ctx);
    let moon = SURVEY[0];
    let safe = speed_words(moon.safe);

    let fall = pad.step(
        format!(
            "Lesson 1 of 4, the fall. You are hovering {} above the pad. {} starts the descent. Then let go and fall. The tone rises as you fall faster.",
            parlor_core::units::length(moon.height),
            sentence_start(&p)
        ),
        |d: &Descent, _| {
            let f = &d.flight;
            (f.started() && !f.engine && f.speed() >= FAST).then(|| {
                format!("Falling {}. Too fast to land.", speed_words(f.speed()))
            })
        },
    )
    .teaches(&[ParlorAction::Primary]);

    let engine = pad.step(
        format!(
            "Lesson 2 of 4, the engine. {} to fire the engine and slow down. Let go when the game says Safe speed.",
            sentence_start(&hold)
        ),
        |d: &Descent, _| {
            let f = &d.flight;
            (f.started() && !f.finished() && !f.engine && f.band == Some(Band::Safe))
                .then(|| "Once you let go, gravity speeds you up again.".to_string())
        },
    );

    // Hints asked before this lesson began, set as it begins.
    let asked = Rc::new(Cell::new(0));
    let (base, watch) = (Rc::clone(&asked), pad.clone());
    let hint = pad
        .step(
            format!(
                "Lesson 3 of 4, the hint. {} calculates when to burn. Press it now.",
                sentence_start(&h)
            ),
            move |d: &Descent, ctx| {
                // The lesson's next line would cut the game's hint off, so it
                // carries the hint itself.
                (d.hints > asked.get()).then(|| d.hint_words(ctx))
            },
        )
        .teaches(&[ParlorAction::Hint])
        .start(move |_| {
            base.set(watch.with(|d| d.hints));
            // The step speaks the hint itself; the game's own would be
            // cut off by the next prompt.
            watch.with_mut(|d| d.lesson_says.insert("hint"));
        });

    let mut coach = Coach::default();
    let burn_now = format!("Burn now. {} until Safe speed.", sentence_start(&hold));
    let ease = format!("Let go. If the game says Too fast, {hold} until Safe speed.");
    let late = format!(
        "{} as soon as the game says Burn now.",
        sentence_start(&hold)
    );
    let tap = format!("Each time the game says Too fast, {hold} until Safe speed.");
    let again = format!("If the game says Too fast, {hold} again until Safe speed.");
    let land = pad.step(
        format!("Lesson 4 of 4, the landing. To land safely, touch down slower than {safe}. Fall until the game says Burn now."),
        move |d: &Descent, ctx| {
            let f = &d.flight;
            match f.outcome {
                Some(Outcome::Landed { speed }) => {
                    return Some(format!("Down safely at {}.", speed_words(speed)));
                }
                Some(Outcome::Crashed { .. }) => {
                    if !coach.crash {
                        coach.crash = true;
                        // Said after the crash: what to change next time.
                        let tip = if coach.burned { &tap } else { &late };
                        ctx.say_queued(tip.clone());
                    }
                    return None;
                }
                None => {}
            }
            if !f.started() {
                // Back at the top after a crash: coach the next descent.
                coach = Coach::default();
                return None;
            }
            if !coach.burn && !f.engine && matches!(advice(f), Advice::Burn { .. }) {
                coach.burn = true;
                ctx.say(burn_now.clone());
            } else if coach.burn && !coach.let_go && f.engine && f.speed() <= f.moon.safe * EASED {
                // Held well past Safe speed: without this a player still
                // holding climbs away from the pad.
                coach.let_go = true;
                if coach.ease {
                    ctx.say("Let go.");
                } else {
                    coach.ease = true;
                    ctx.say(ease.clone());
                }
            } else if coach.burned && !coach.ease && !f.engine {
                // Let go at Safe speed, before the Let go call: the lander
                // speeds up again, so say what to do when it does.
                coach.ease = true;
                ctx.say_queued(again.clone());
            }
            if coach.burn && f.engine {
                coach.burned = true;
            }
            if !f.engine {
                coach.let_go = false;
            }
            None
        },
    );

    let watch = pad.clone();
    let land = land.start(move |_| {
        watch.with_mut(|d| {
            d.lesson_says.remove("hint");
            d.lesson_says.insert("landed");
        });
    });

    let status = pad.step_press(
        format!(
            "{} reports your height, speed, and fuel. Press it now.",
            sentence_start(&s)
        ),
        ParlorAction::Status,
    );
    let call = pad.step_press(
        format!(
            "{} requests an immediate call-out. Press it now.",
            sentence_start(&t)
        ),
        ParlorAction::Secondary,
    );

    Lesson::new(
        ID,
        "Soft Landing",
        "You are at the controls of a small lander above the landing pad",
    )
    .step(fall)
    .step(engine)
    .step(hint)
    .step(status)
    .step(call)
    .step(land)
}
