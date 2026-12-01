//! The tutorial: one cup of Sencha, brewed on the real kettle.

use std::cell::RefCell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Parlor, ParlorAction, Reply, Step};

use crate::rules::{strength_words, Cue, Service};
use crate::sound::{self, KettleSong};
use crate::teas::{Tea, TEAS};
use crate::ID;

/// The tea the lesson brews: a green tea, so the player pours before the
/// boil.
const SENCHA: usize = 1;
/// How far from the tea's heat a learner's pour still counts.
const NEAR: f64 = 10.0;

struct Brew {
    shelf: usize,
    service: Service,
    song: KettleSong,
}

fn starters() -> Vec<&'static Tea> {
    TEAS.iter().filter(|t| t.price().is_none()).collect()
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (u, d, p, t, s, h) = (
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );
    let sencha = &TEAS[SENCHA];
    let brew = Rc::new(RefCell::new(Brew {
        shelf: 0,
        service: Service::new(false),
        song: KettleSong::default(),
    }));

    let b = Rc::clone(&brew);
    let shelf = Step::new(
        format!(
            "{} and {d} move along your tea shelf. Find Sencha, then press {p} to put it in the pot.",
            sentence_start(&u)
        ),
        move |ctx, a| {
            let mut b = b.borrow_mut();
            let teas = starters();
            match a {
                ParlorAction::Down => b.shelf = (b.shelf + 1) % teas.len(),
                ParlorAction::Up => b.shelf = (b.shelf + teas.len() - 1) % teas.len(),
                ParlorAction::Primary => {
                    let tea = teas[b.shelf];
                    if tea.id != sencha.id {
                        sound::play(ctx, sound::NOPE);
                        return Reply::say("This lesson uses Sencha. Choose Sencha from the shelf.");
                    }
                    sound::play(ctx, sound::TIN);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    b.service.choose(tea);
                    // The next step says what Sencha wants, so it is not said twice.
                    return Reply::done("Sencha in the pot.");
                }
                _ => return Reply::Nudge,
            }
            sound::play(ctx, sound::SHELF);
            ctx.rumble(hearken::rumble::Effect::tap());
            let tea = teas[b.shelf];
            Reply::say(format!("{}. {}", tea.name, tea.about))
        },
    )
    .teaches(&[ParlorAction::Up, ParlorAction::Down, ParlorAction::Primary]);

    let b = Rc::clone(&brew);
    let b2 = Rc::clone(&brew);
    let kettle = Step::new(
        format!(
            "{} puts the kettle on. It rumbles as it warms, then hisses from about {}. Sencha wants water around {}, before the whistle: press {p} again to pour then. {} checks the temperature.",
            sentence_start(&p),
            degrees(80.0),
            degrees(sencha.heat as f64),
            sentence_start(&s)
        ),
        move |ctx, a| {
            let mut b = b.borrow_mut();
            let heating = b.song.playing();
            match a {
                ParlorAction::Status => Reply::say(format!(
                    "{}, {}.",
                    format!("{} degrees", b.service.kettle.degrees()),
                    b.service.kettle.stage().words()
                )),
                ParlorAction::Primary if !heating => {
                    sound::play(ctx, sound::KETTLE_ON);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    b.service.heat();
                    let temp = b.service.kettle.temp;
                    b.song.start(ctx, temp);
                    Reply::say("Kettle on.")
                }
                ParlorAction::Primary => {
                    sound::play(ctx, sound::POUR);
                    ctx.rumble(hearken::rumble::Effect::bump(0.2));
                    b.song.stop(ctx);
                    let heat = b.service.pour();
                    let deg = degrees(heat);
                    let want = sencha.heat as f64;
                    if (heat - want).abs() <= NEAR {
                        // Close enough to go on, but only a near pour is right.
                        let how = if (heat - want).abs() <= crate::rules::HEAT_SLACK {
                            "right"
                        } else if heat > want {
                            "a little hot"
                        } else {
                            "a little cool"
                        };
                        Reply::done(format!("Poured at {deg}, {how} for Sencha. The leaves are steeping."))
                    } else {
                        let why = if heat > want {
                            "too hot: green tea turns bitter"
                        } else {
                            "too cool: the tea stays thin"
                        };
                        b.service.kettle.temp = crate::rules::ROOM;
                        b.service.choose(sencha);
                        Reply::say(format!(
                            "Poured at {deg}, {why}. Fresh water in the kettle. Press {} to try again.",
                            ctx.control_name(ParlorAction::Primary)
                        ))
                    }
                }
                _ => Reply::Nudge,
            }
        },
    )
    .teaches(&[ParlorAction::Status])
    .tick(move |ctx, dt| {
        let mut b = b2.borrow_mut();
        if !b.song.playing() {
            return None;
        }
        let cues = b.service.update(dt);
        let temp = b.service.kettle.temp;
        b.song.follow(ctx, temp);
        cues.into_iter().find_map(|c| match c {
            Cue::Stage(stage) => Some(Reply::say(stage.call_out())),
            _ => None,
        })
    });

    let b = Rc::clone(&brew);
    let b2 = Rc::clone(&brew);
    let p_lift = p.clone();
    let steep = Step::new(
        format!(
            "The clock ticks once a second while it steeps. Sencha wants 6 ticks. {} checks the steam, and {p} lifts the leaves out.",
            sentence_start(&t)
        ),
        move |ctx, a| {
            let mut b = b.borrow_mut();
            let words = strength_words(b.service.steeped, sencha.steep as f64);
            match a {
                ParlorAction::Secondary => Reply::say(format!("You breathe in the steam: {words}.")),
                ParlorAction::Primary => {
                    let ready = strength_words(sencha.steep as f64, sencha.steep as f64);
                    if words != ready && b.service.steeped < sencha.steep as f64 {
                        // Too soon: the leaves stay in for another try.
                        return Reply::say(format!(
                            "Not yet: {words}. Wait until it is {ready}, then {p_lift} lifts the leaves."
                        ));
                    }
                    sound::play(ctx, sound::LIFT);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    let secs = b.service.seconds();
                    b.service.lift();
                    // Praise only what the strength words call ready.
                    let close = words == strength_words(sencha.steep as f64, sencha.steep as f64);
                    let after = if close {
                        "A guest would love it."
                    } else {
                        "Each tea likes its own steep, and the guest still enjoys the cup."
                    };
                    Reply::done(format!(
                        "Leaves out at {}, {words}. {after}",
                        crate::talk::seconds_words(secs)
                    ))
                }
                _ => Reply::Nudge,
            }
        },
    )
    .tick({
        // The lesson says once when the steep is ready, so the player
        // need not count.
        let mut told = false;
        move |ctx, dt| {
        let mut b = b2.borrow_mut();
        let ready = strength_words(sencha.steep as f64, sencha.steep as f64);
        let before = strength_words(b.service.steeped, sencha.steep as f64);
        let cues = b.service.update(dt);
        let now = strength_words(b.service.steeped, sencha.steep as f64);
        if !told && now == ready && before != ready {
            told = true;
            ctx.say(format!("{}.", sentence_start(ready)));
        }
        for cue in cues {
            match cue {
                Cue::Tick(_) => {
                    sound::play(ctx, sound::TICK);
                }
                Cue::LongSteep => {
                    sound::play(ctx, sound::LIFT);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    return Some(Reply::done(
                        "The leaves steeped so long they came out on their own. Very strong.",
                    ));
                }
                _ => {}
            }
        }
        None
        }
    })
    .start(|ctx| {
        sound::play(ctx, sound::TICK);
    })
    .teaches(&[ParlorAction::Secondary]);

    let hint = Step::press(
        format!(
            "{} gives a hint, like which teas suit a guest. Press it now.",
            sentence_start(&h)
        ),
        ParlorAction::Hint,
        move |ctx| {
            sound::play(ctx, sound::HINT);
            sencha.needs()
        },
    );

    let b = Rc::clone(&brew);
    Lesson::new(
        ID,
        "Slow Kettle",
        "You run a small tea house at your own pace, where every cup is welcome",
    )
    .step(shelf)
    .step(kettle)
    .step(steep)
    .step(hint)
    .on_exit(move |ctx| b.borrow_mut().song.stop(ctx))
}

/// "75 degrees": the lesson speaks Celsius, like the rest of the game.
fn degrees(d: f64) -> String {
    format!("{} degrees", d.round() as i64)
}
