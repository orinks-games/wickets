//! The tutorial: lanes, the four tools, the traffic met in the player's
//! own lane, then the deeper rail's threats: a hunter drone, crossing
//! traffic, a bend and the Interceptor. The guided run then teaches the
//! rest in the corridor.
//!
//! The deeper threats run on a clock, as they do on the rail, but slower.
//! Each one waits for the step's line to end (its `start`), and one that
//! catches the player says why and comes again until it is met right.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::{Bus, Ctx, Sound, Vec3};
use parlor_core::{Lesson, Parlor, ParlorAction, Reply, Step};

use crate::cues;
use crate::rules::{LOCK_S, RAM_S};
use crate::screens::{lane_x, AHEAD_DISTANCE, BEHIND_DISTANCE};
use crate::ID;

const LANES: [&str; 3] = ["Left lane", "Center lane", "Right lane"];

/// Plays `key` from `lane`, a few metres ahead of a skimmer in `at`.
fn ahead(ctx: &mut Ctx<Parlor>, key: &str, lane: usize, at: usize) {
    let pos = Vec3::new(lane_x(lane) - lane_x(at), 3.0, 0.0);
    ctx.audio.play_at(key, pos, Bus::EFFECTS);
}

/// Where `lane` is heard from a skimmer in `at`, `y` metres ahead.
fn heard(lane: usize, at: usize, y: f32) -> Vec3 {
    Vec3::new(lane_x(lane) - lane_x(at), y, 0.0)
}

/// A looping sound a step keeps going, such as the Interceptor's engine:
/// one at a time, stopped when the lesson closes.
#[derive(Default)]
struct Engine(Option<(Sound, &'static str)>);

impl Engine {
    /// Plays `key` at `pos`, moving it if it is already playing.
    fn run(&mut self, ctx: &mut Ctx<Parlor>, key: &'static str, pos: Vec3) {
        let pos = Some(pos);
        match self.0 {
            Some((sound, playing)) if playing == key => ctx.audio.set_position(sound, pos),
            _ => {
                self.stop(ctx);
                self.0 = Some((ctx.audio.start_loop(key, pos, Bus::EFFECTS), key));
            }
        }
    }

    fn stop(&mut self, ctx: &mut Ctx<Parlor>) {
        if let Some((sound, _)) = self.0.take() {
            ctx.audio.stop(sound, 150);
        }
    }
}

type Shared<T> = Rc<RefCell<T>>;

/// Shifts one lane, as the rail does: a snap, or the edge.
fn shift(ctx: &mut Ctx<Parlor>, lane: &Cell<usize>, a: ParlorAction) -> Option<String> {
    let at = lane.get();
    let to = match a {
        ParlorAction::Left if at > 0 => at - 1,
        ParlorAction::Right if at < 2 => at + 1,
        ParlorAction::Left | ParlorAction::Right => {
            ctx.audio.play(cues::EDGE, Bus::EFFECTS);
            ctx.rumble(hearken::rumble::Effect::bump(0.3));
            return Some("Rail edge.".to_string());
        }
        _ => return None,
    };
    lane.set(to);
    ctx.audio.play(cues::SHIFT, Bus::EFFECTS);
    ctx.rumble(hearken::rumble::Effect::tap());
    Some(format!("{}.", LANES[to]))
}

/// The tutorial, with its own music in place of the title's (see
/// [`crate::music`]).
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let music = Rc::new(RefCell::new(crate::music::LessonMusic::new()));
    let m = Rc::clone(&music);
    let engine: Shared<Engine> = Rc::default();
    let e = Rc::clone(&engine);
    steps(ctx, &engine)
        .every_frame(move |ctx, step, dt| m.borrow_mut().frame(ctx, step, dt))
        .on_exit(move |ctx| {
            music.borrow_mut().stop(ctx);
            e.borrow_mut().stop(ctx);
        })
}

/// The tutorial's steps, naming the player's own controls.
fn steps(ctx: &mut Ctx<Parlor>, engine: &Shared<Engine>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, boost, fire, slow, prio) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
        k(ParlorAction::Down),
        k(ParlorAction::Up),
    );
    let lane = Rc::new(Cell::new(1));

    let ln = Rc::clone(&lane);
    let mut been_left = false;
    let lanes = Step::new(
        format!(
            "You are in the center of three lanes. {} shifts left, and {r} shifts right. Shift left, then all the way to the right.",
            sentence_start(&l)
        ),
        move |ctx, a| {
            let Some(line) = shift(ctx, &ln, a) else {
                return Reply::Nudge;
            };
            been_left |= ln.get() == 0;
            if been_left && ln.get() == 2 {
                Reply::done(line)
            } else {
                Reply::say(line)
            }
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    let tools = Step::each(
        format!(
            "You carry four emergency tools. {} fires boost, {fire} fires the rail gun, {slow} triggers a slowdown pulse, and {prio} uses priority override. Try each tool.",
            sentence_start(&boost)
        ),
        vec![
            (
                ParlorAction::Primary,
                Box::new(|ctx: &mut Ctx<Parlor>| {
                    ctx.audio.play(cues::BOOST, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::sweep_right());
                    "Boost. It smashes through blockers, then needs time to recharge.".to_string()
                }),
            ),
            (
                ParlorAction::Secondary,
                Box::new(|ctx: &mut Ctx<Parlor>| {
                    ctx.audio.play(cues::RAILGUN, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    "Rail gun. It locks onto drones and unstable vehicles in the last second of their approach."
                        .to_string()
                }),
            ),
            (
                ParlorAction::Down,
                Box::new(|ctx: &mut Ctx<Parlor>| {
                    ctx.audio.play(cues::SLOWDOWN, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::bump(0.3));
                    "Slowdown pulse. It eases fast passers and priority traffic for a few seconds."
                        .to_string()
                }),
            ),
            (
                ParlorAction::Up,
                Box::new(|ctx: &mut Ctx<Parlor>| {
                    ctx.audio.play(cues::OVERRIDE, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::sweep_left());
                    "Priority override. It holds priority traffic for you, whatever lane you are in.".to_string()
                }),
            ),
        ],
        "Slowdown pulses and priority overrides have limited charges. Boost recharges between uses.",
    );

    let ln = Rc::clone(&lane);
    let ln2 = Rc::clone(&lane);
    let flow = Step::new(
        "That pulse on your left is friendly traffic. Shift left into its lane to meet it.",
        move |ctx, a| {
            let Some(line) = shift(ctx, &ln, a) else {
                return Reply::Nudge;
            };
            if ln.get() == 0 {
                ctx.audio.play(cues::CLEAN, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::tap());
                Reply::done(format!("{line} Clean pass: you met it in its lane"))
            } else {
                Reply::say(format!("{line} Its lane is the left lane."))
            }
        },
    )
    .start(move |ctx| ahead(ctx, cues::FLOW, 0, ln2.get()));

    // The flow step leaves the skimmer in the left lane, so the fast
    // passer comes on the far side: two shifts to join it, or one pulse.
    let ln = Rc::clone(&lane);
    let ln2 = Rc::clone(&lane);
    let slow_act = if ctx.uses_touch() {
        slow.clone()
    } else {
        format!("press {slow}")
    };
    let fast = Step::new(
        format!(
            "That sound on your right is a fast passer. Shift into its lane, or {slow_act} for a slowdown pulse."
        ),
        move |ctx, a| {
            const CLEARED: &str = "Cleared.";
            if a == ParlorAction::Down {
                ctx.audio.play(cues::SLOWDOWN, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::bump(0.3));
                ctx.audio.play(cues::CLEAN, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::tap());
                return Reply::done(CLEARED);
            }
            let Some(line) = shift(ctx, &ln, a) else {
                return Reply::Nudge;
            };
            if ln.get() == 2 {
                ctx.audio.play(cues::CLEAN, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::tap());
                Reply::done(format!("{line} {CLEARED}"))
            } else {
                Reply::say(line)
            }
        },
    )
    .start(move |ctx| ahead(ctx, cues::FAST, 2, ln2.get()));

    // Debris comes in whatever lane the fast passer left you in.
    let ln = Rc::clone(&lane);
    let ln2 = Rc::clone(&lane);
    let hit = Rc::new(Cell::new(0));
    let hit2 = Rc::clone(&hit);
    let debris = Step::new(
        "That sound ahead in your lane is debris. Shift into another lane.",
        move |ctx, a| {
            let Some(line) = shift(ctx, &ln, a) else {
                return Reply::Nudge;
            };
            if ln.get() != hit.get() {
                ctx.audio.play(cues::PASS, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::tap());
                Reply::done(format!("{line} Dodged: it went by in another lane"))
            } else {
                Reply::say(line)
            }
        },
    )
    .start(move |ctx| {
        hit2.set(ln2.get());
        ahead(ctx, cues::DEBRIS, ln2.get(), ln2.get());
    });

    let blockade = Step::new(
        format!(
            "A blockade is ahead, across all three lanes. {} to boost through it now.",
            ctx.control_prompt(ParlorAction::Primary)
        ),
        |ctx, a| match a {
            ParlorAction::Primary => {
                ctx.audio.play(cues::SMASH, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::thump(1.0));
                Reply::done("Breached")
            }
            ParlorAction::Left | ParlorAction::Right => {
                ctx.audio.play(cues::EDGE, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::bump(0.3));
                Reply::say("No lane is clear. Boost through it.")
            }
            _ => Reply::Nudge,
        },
    )
    .start(|ctx| {
        ctx.audio.play(cues::BLOCKADE, Bus::EFFECTS);
        ctx.rumble(hearken::rumble::Effect::thump(0.5));
        ctx.audio.play(cues::BOOST_CHIME, Bus::EFFECTS);
    });

    let hunter = hunter_step(&lane, &fire);
    let crossing = crossing_step(&lane, &slow_act);
    let bend = bend_step(&lane, engine);
    let (lock, ram, ahead) = interceptor_steps(&lane, engine, &fire, &slow);

    Lesson::new(
        ID,
        "Neon Rail",
        "You are piloting a stolen combat skimmer through the dead transit lines of Black Sky City",
    )
    .step(lanes)
    .step(tools)
    .step(flow)
    .step(fast)
    .step(debris)
    .step(hunter)
    .step(crossing)
    .step(bend)
    .step(blockade)
    .step(lock)
    .step(ram)
    .step(ahead)
}

/// How long the tutorial's hunter tracks you before its lock tone.
pub const HUNTER_TRACK_S: f64 = 2.5;
/// How long after its lock tone the tutorial's hunter arrives.
pub const HUNTER_ARRIVE_S: f64 = 2.5;
/// A pause before a threat comes again, after it caught the player.
pub const AGAIN_S: f64 = 2.5;

/// A hunter drone: it follows your lane until its lock tone, then holds.
fn hunter_step(lane: &Rc<Cell<usize>>, fire: &str) -> Step {
    #[derive(Clone, Copy, PartialEq)]
    enum Hunt {
        Waiting,
        Tracking,
        Locked,
        Again,
    }
    // Where it is, how long it has been in this state, and its lane.
    let state = Rc::new(Cell::new((Hunt::Waiting, 0.0, 1usize)));
    let (ln, st) = (Rc::clone(lane), Rc::clone(&state));
    let on_key = move |ctx: &mut Ctx<Parlor>, a: ParlorAction| {
        let (hunt, _, at) = st.get();
        match a {
            ParlorAction::Left | ParlorAction::Right => {
                let Some(line) = shift(ctx, &ln, a) else {
                    return Reply::Nudge;
                };
                let now = ln.get();
                match hunt {
                    Hunt::Locked if now != at => {
                        ctx.audio
                            .play_at(cues::PASS, heard(at, now, 1.0), Bus::EFFECTS);
                        Reply::done(format!("{line} Dodged: it locked the lane you left"))
                    }
                    Hunt::Tracking if now != at => {
                        st.set((Hunt::Tracking, 0.0, now));
                        ctx.audio
                            .play_at(cues::HUNTER_HOP, heard(now, now, 3.0), Bus::EFFECTS);
                        Reply::say(format!("{line} It followed you."))
                    }
                    _ => Reply::say(line),
                }
            }
            ParlorAction::Secondary | ParlorAction::Primary if hunt == Hunt::Locked => {
                if a == ParlorAction::Secondary {
                    ctx.audio.play(cues::RAILGUN, Bus::EFFECTS);
                    ctx.audio
                        .play_at(cues::RAILGUN_HIT, heard(at, at, 2.0), Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    Reply::done("Threat cleared")
                } else {
                    ctx.audio.play(cues::BOOST, Bus::EFFECTS);
                    ctx.audio.play(cues::SMASH, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::thump(0.6));
                    Reply::done("Smashed through it")
                }
            }
            ParlorAction::Secondary | ParlorAction::Primary => {
                ctx.audio.play(cues::NO_LOCK, Bus::EFFECTS);
                Reply::say("Wait for the lock tone.")
            }
            _ => Reply::Nudge,
        }
    };
    let (ln, st) = (Rc::clone(lane), Rc::clone(&state));
    let ln2 = Rc::clone(lane);
    let st2 = Rc::clone(&state);
    Step::new(
        format!(
            "That chirp ahead in your lane is a hunter drone. It follows your lane, then sounds a lock tone and holds. After the tone, shift out, or fire with {fire}."
        ),
        on_key,
    )
    .start(move |ctx| {
        let at = ln.get();
        st.set((Hunt::Tracking, 0.0, at));
        ctx.audio.play_at(cues::HUNTER, heard(at, at, 3.0), Bus::EFFECTS);
    })
    .tick(move |ctx, dt| {
        let (hunt, t, at) = st2.get();
        let t = t + dt;
        let now = ln2.get();
        match hunt {
            Hunt::Waiting => None,
            Hunt::Tracking if t >= HUNTER_TRACK_S => {
                st2.set((Hunt::Locked, 0.0, at));
                ctx.audio.play_at(cues::HUNTER_LOCK, heard(at, now, 2.0), Bus::EFFECTS);
                None
            }
            Hunt::Locked if t >= HUNTER_ARRIVE_S => {
                st2.set((Hunt::Again, 0.0, at));
                ctx.audio.play(cues::IMPACT, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::thump(0.6));
                Some(Reply::say("Hunter hit. After the lock tone, shift out or fire. Again."))
            }
            Hunt::Again if t >= AGAIN_S => {
                st2.set((Hunt::Tracking, 0.0, now));
                ctx.audio.play_at(cues::HUNTER, heard(now, now, 3.0), Bus::EFFECTS);
                None
            }
            _ => {
                st2.set((hunt, t, at));
                None
            }
        }
    })
}

/// How long the tutorial's crossing traffic takes from one lane to the
/// next: twice the rail's, so there is time to step in behind it.
pub const CROSS_STEP_S: f64 = 1.2;

/// Crossing traffic: it sweeps the three lanes in turn, hitting only the
/// lane it is passing. It starts on the side away from the player, so
/// staying put is always hit, and the way out is a lane it has crossed.
fn crossing_step(lane: &Rc<Cell<usize>>, slow: &str) -> Step {
    // Lanes passed (None before it starts), time since the last, and
    // whether it comes from the left.
    #[derive(Clone, Copy)]
    struct Sweep {
        passed: Option<usize>,
        t: f64,
        from_left: bool,
        again: bool,
    }
    let state = Rc::new(Cell::new(Sweep {
        passed: None,
        t: 0.0,
        from_left: true,
        again: false,
    }));
    let sweep_lane = |s: Sweep, n: usize| if s.from_left { n } else { 2 - n };
    let begin = |ctx: &mut Ctx<Parlor>, st: &Cell<Sweep>, at: usize| {
        let from_left = at != 0;
        st.set(Sweep {
            passed: Some(0),
            t: 0.0,
            from_left,
            again: false,
        });
        let side = if from_left { 0 } else { 2 };
        ctx.audio
            .play_at(cues::CROSSING, heard(side, at, 3.0), Bus::EFFECTS);
    };
    let (ln, st) = (Rc::clone(lane), Rc::clone(&state));
    let on_key = move |ctx: &mut Ctx<Parlor>, a: ParlorAction| {
        let s = st.get();
        let live = s.passed.is_some() && !s.again;
        match a {
            ParlorAction::Down if live => {
                ctx.audio.play(cues::SLOWDOWN, Bus::EFFECTS);
                ctx.audio.play(cues::CLEAN, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::bump(0.3));
                Reply::done("Crossing eased past")
            }
            ParlorAction::Left | ParlorAction::Right => match shift(ctx, &ln, a) {
                Some(line) => Reply::say(line),
                None => Reply::Nudge,
            },
            _ => Reply::Nudge,
        }
    };
    let (ln, st) = (Rc::clone(lane), Rc::clone(&state));
    let (ln2, st2) = (Rc::clone(lane), Rc::clone(&state));
    Step::new(
        format!(
            "That is crossing traffic. It sweeps across all three lanes and hits only the lane it is passing. Shift into a lane just after it crosses it, or {slow} to ease it past."
        ),
        on_key,
    )
    .start(move |ctx| begin(ctx, &st, ln.get()))
    .tick(move |ctx, dt| {
        let mut s = st2.get();
        let passed = s.passed?;
        s.t += dt;
        let now = ln2.get();
        if s.again {
            st2.set(s);
            if s.t >= AGAIN_S {
                begin(ctx, &st2, now);
            }
            return None;
        }
        if s.t < CROSS_STEP_S {
            st2.set(s);
            return None;
        }
        // It passes the next lane.
        let at = sweep_lane(s, passed);
        ctx.audio.play_at(cues::CROSSING, heard(at, now, 0.5), Bus::EFFECTS);
        if at == now {
            st2.set(Sweep {
                again: true,
                t: 0.0,
                ..s
            });
            ctx.audio.play(cues::IMPACT, Bus::EFFECTS);
            ctx.rumble(hearken::rumble::Effect::thump(0.6));
            return Some(Reply::say(
                "Crossing traffic hit. Shift in just after it crosses a lane. Again.",
            ));
        }
        if passed == 2 {
            ctx.audio.play(cues::CLEAN, Bus::EFFECTS);
            ctx.rumble(hearken::rumble::Effect::tap());
            return Some(Reply::done("Clean: you stepped in behind it"));
        }
        st2.set(Sweep {
            passed: Some(passed + 1),
            t: 0.0,
            ..s
        });
        None
    })
}

/// How long after the tutorial bend's warning its middle comes.
pub const BEND_MIDDLE_S: f64 = 4.0;
/// A boost this close before the middle holds the lane: the rail's own
/// boost, with a little slack.
pub const BEND_BOOST_S: f64 = 1.5;

/// A bend: at its middle the skimmer slides one lane to the outside, and
/// in the outside lane it scrapes the wall. It bends away from the
/// player's side, so a player on an edge starts in the outside lane.
fn bend_step(lane: &Rc<Cell<usize>>, engine: &Shared<Engine>) -> Step {
    #[derive(Clone, Copy)]
    struct Curve {
        /// -1 for a bend left, 1 for a bend right; 0 before it starts.
        dir: i32,
        t: f64,
        /// When boost was last pressed.
        boost: f64,
        again: bool,
    }
    let state = Rc::new(Cell::new(Curve {
        dir: 0,
        t: 0.0,
        boost: f64::NEG_INFINITY,
        again: false,
    }));
    let begin = |ctx: &mut Ctx<Parlor>, st: &Cell<Curve>, rail: &Shared<Engine>, at: usize| {
        let dir = if at == 0 { 1 } else { -1 };
        st.set(Curve {
            dir,
            t: 0.0,
            boost: f64::NEG_INFINITY,
            again: false,
        });
        let side = if dir < 0 { 0 } else { 2 };
        ctx.audio
            .play_at(cues::BEND_TONE, heard(side, at, 2.0), Bus::EFFECTS);
        // The outside rail sings, beside the outside lane.
        let x = -(dir as f32) * 1.5 * crate::screens::LANE_SPACING - lane_x(at);
        rail.borrow_mut()
            .run(ctx, cues::BEND_RAIL, Vec3::new(x, 1.0, 0.0));
        ctx.say(if dir < 0 { "Bend left." } else { "Bend right." });
    };
    let (ln, st) = (Rc::clone(lane), Rc::clone(&state));
    let on_key = move |ctx: &mut Ctx<Parlor>, a: ParlorAction| match a {
        ParlorAction::Primary => {
            let mut c = st.get();
            c.boost = c.t;
            st.set(c);
            ctx.audio.play(cues::BOOST, Bus::EFFECTS);
            ctx.rumble(hearken::rumble::Effect::sweep_right());
            Reply::say("Boost.")
        }
        ParlorAction::Left | ParlorAction::Right => match shift(ctx, &ln, a) {
            Some(line) => Reply::say(line),
            None => Reply::Nudge,
        },
        _ => Reply::Nudge,
    };
    let (ln, st, rail) = (Rc::clone(lane), Rc::clone(&state), Rc::clone(engine));
    let (ln2, st2, rail2) = (Rc::clone(lane), Rc::clone(&state), Rc::clone(engine));
    Step::new(
        "That tone warns of a bend, from the side it bends to. At its middle you slide one lane to the outside, and in the outside lane you scrape the wall. Move to the inside, or boost at the middle.",
        on_key,
    )
    .start(move |ctx| begin(ctx, &st, &rail, ln.get()))
    .tick(move |ctx, dt| {
        let mut c = st2.get();
        if c.dir == 0 {
            return None;
        }
        c.t += dt;
        st2.set(c);
        let now = ln2.get();
        if c.again {
            if c.t >= AGAIN_S {
                begin(ctx, &st2, &rail2, now);
            }
            return None;
        }
        if c.t < BEND_MIDDLE_S {
            return None;
        }
        rail2.borrow_mut().stop(ctx);
        if c.t - c.boost <= BEND_BOOST_S {
            ctx.audio.play(cues::CLEAN, Bus::EFFECTS);
            return Some(Reply::done("Boost held your lane"));
        }
        let outside = if c.dir < 0 { 2 } else { 0 };
        if now == outside {
            st2.set(Curve {
                again: true,
                t: 0.0,
                ..c
            });
            ctx.audio.play(cues::BEND_SCRAPE, Bus::EFFECTS);
            ctx.rumble(hearken::rumble::Effect::thump(0.5));
            return Some(Reply::say(
                "Wall scrape. Move to the inside before the middle, or boost just before it. Again.",
            ));
        }
        let to = if c.dir < 0 { now + 1 } else { now - 1 };
        ln2.set(to);
        ctx.audio.play(cues::BEND_SLIDE, Bus::EFFECTS);
        ctx.rumble(hearken::rumble::Effect::tap());
        Some(Reply::done(format!("{}. Clear of the wall", LANES[to])))
    })
}

/// How long the tutorial's Interceptor shadows you before it moves.
pub const SHADOW_TUTOR_S: f64 = 2.5;
/// A little more than the rail's windows, for a shift heard late.
pub const GRACE_S: f64 = 0.3;

/// The Interceptor, in three steps: its lock (shift out), its ram (shift
/// out, and it shoots past), then shooting it down ahead.
fn interceptor_steps(
    lane: &Rc<Cell<usize>>,
    engine: &Shared<Engine>,
    fire: &str,
    slow: &str,
) -> (Step, Step, Step) {
    // The lane the craft is in.
    let craft = Rc::new(Cell::new(1));
    let lock = mover(
        Mover {
            prompt: "That muffled engine behind you is the Interceptor. When rising beeps play, it has locked your lane. Shift out before they end.".to_string(),
            cue: cues::INTERCEPTOR_LOCK,
            window: LOCK_S,
            pulse: false,
            caught: "Locked on. Shift out as the beeps start. Again.",
            done: "Clear of its lock",
        },
        lane,
        &craft,
        engine,
    );
    let ram = mover(
        Mover {
            prompt: format!(
                "When its engine surges, it rams your lane. Shift out, and it shoots past you. {} also forces it ahead.",
                sentence_start(slow)
            ),
            cue: cues::INTERCEPTOR_RAM,
            window: RAM_S,
            pulse: true,
            caught: "Rammed. Shift out as its engine surges. Again.",
            done: "It shot past you",
        },
        lane,
        &craft,
        engine,
    );

    // Ahead: its clear engine in the lane it passed in. Two hits.
    let hits = Rc::new(Cell::new(0));
    let (en, h, ln, cr) = (
        Rc::clone(engine),
        Rc::clone(&hits),
        Rc::clone(lane),
        Rc::clone(&craft),
    );
    let ahead = Step::new(
        format!("Now it is ahead, and its engine sounds clear. Fire with {fire}. It takes 2 hits."),
        move |ctx, a| match a {
            ParlorAction::Secondary => {
                ctx.audio.play(cues::RAILGUN, Bus::EFFECTS);
                h.set(h.get() + 1);
                if h.get() >= 2 {
                    en.borrow_mut().stop(ctx);
                    ctx.audio.play(cues::INTERCEPTOR_DOWN, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::thump(0.8));
                    Reply::done("Interceptor down")
                } else {
                    ctx.audio.play(cues::INTERCEPTOR_HIT, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    Reply::say("Hit. Once more.")
                }
            }
            ParlorAction::Left | ParlorAction::Right => match shift(ctx, &ln, a) {
                Some(line) => {
                    let pos = heard(cr.get(), ln.get(), AHEAD_DISTANCE);
                    en.borrow_mut().run(ctx, cues::INTERCEPTOR_AHEAD, pos);
                    Reply::say(line)
                }
                None => Reply::Nudge,
            },
            _ => Reply::Nudge,
        },
    );
    let (en, h, ln, cr) = (
        Rc::clone(engine),
        Rc::clone(&hits),
        Rc::clone(lane),
        Rc::clone(&craft),
    );
    let ahead = ahead.start(move |ctx| {
        h.set(0);
        let pos = heard(cr.get(), ln.get(), AHEAD_DISTANCE);
        en.borrow_mut().run(ctx, cues::INTERCEPTOR_AHEAD, pos);
    });
    (lock, ram, ahead)
}

/// One of the Interceptor's moves, as a step.
struct Mover {
    prompt: String,
    /// What it sounds as it moves: beeps in your lane, or its surge.
    cue: &'static str,
    /// How long you have to shift out once it moves.
    window: f64,
    /// Whether a slowdown pulse forces it ahead, ending the step.
    pulse: bool,
    /// Said when it catches you.
    caught: &'static str,
    /// Said, after the lane, when you shift clear.
    done: &'static str,
}

/// The Interceptor shadows you from behind, following your shifts a beat
/// late, then makes its move: shift out of its lane before the window
/// ends. A ram you leave shoots it past you, ahead.
fn mover(
    m: Mover,
    lane: &Rc<Cell<usize>>,
    craft: &Rc<Cell<usize>>,
    engine: &Shared<Engine>,
) -> Step {
    #[derive(Clone, Copy, PartialEq)]
    enum Phase {
        Waiting,
        Shadowing,
        Moving,
        Again,
    }
    let state = Rc::new(Cell::new((Phase::Waiting, 0.0)));
    let begin = |ctx: &mut Ctx<Parlor>,
                 st: &Cell<(Phase, f64)>,
                 cr: &Cell<usize>,
                 en: &Shared<Engine>,
                 at: usize| {
        st.set((Phase::Shadowing, 0.0));
        cr.set(at);
        en.borrow_mut().run(
            ctx,
            cues::INTERCEPTOR_BEHIND,
            heard(at, at, BEHIND_DISTANCE),
        );
    };
    let ram = m.cue == cues::INTERCEPTOR_RAM;
    let (ln, st, cr, en) = (
        Rc::clone(lane),
        Rc::clone(&state),
        Rc::clone(craft),
        Rc::clone(engine),
    );
    let done = m.done;
    let pulse = m.pulse;
    let on_key = move |ctx: &mut Ctx<Parlor>, a: ParlorAction| {
        let (phase, _) = st.get();
        let live = matches!(phase, Phase::Shadowing | Phase::Moving);
        let ahead = |ctx: &mut Ctx<Parlor>, now: usize| {
            en.borrow_mut().run(
                ctx,
                cues::INTERCEPTOR_AHEAD,
                heard(cr.get(), now, AHEAD_DISTANCE),
            );
        };
        match a {
            ParlorAction::Down if pulse && live => {
                ctx.audio.play(cues::SLOWDOWN, Bus::EFFECTS);
                ctx.rumble(hearken::rumble::Effect::bump(0.3));
                ahead(ctx, ln.get());
                Reply::done("Forced ahead")
            }
            ParlorAction::Left | ParlorAction::Right => {
                let Some(line) = shift(ctx, &ln, a) else {
                    return Reply::Nudge;
                };
                let now = ln.get();
                if phase == Phase::Moving && now != cr.get() {
                    st.set((Phase::Waiting, 0.0));
                    if ram {
                        ahead(ctx, now);
                    }
                    Reply::done(format!("{line} {done}"))
                } else {
                    Reply::say(line)
                }
            }
            _ => Reply::Nudge,
        }
    };
    let (ln, st, cr, en) = (
        Rc::clone(lane),
        Rc::clone(&state),
        Rc::clone(craft),
        Rc::clone(engine),
    );
    let (ln2, st2, cr2, en2) = (
        Rc::clone(lane),
        Rc::clone(&state),
        Rc::clone(craft),
        Rc::clone(engine),
    );
    let (cue, window, caught) = (m.cue, m.window, m.caught);
    Step::new(m.prompt, on_key)
        .start(move |ctx| begin(ctx, &st, &cr, &en, ln.get()))
        .tick(move |ctx, dt| {
            let (phase, t) = st2.get();
            let t = t + dt;
            let now = ln2.get();
            match phase {
                Phase::Waiting => None,
                Phase::Shadowing => {
                    // It follows your shifts a beat late.
                    if cr2.get() != now && t >= crate::rules::SHADOW_REACT {
                        cr2.set(now);
                        en2.borrow_mut().run(
                            ctx,
                            cues::INTERCEPTOR_BEHIND,
                            heard(now, now, BEHIND_DISTANCE),
                        );
                    }
                    if t >= SHADOW_TUTOR_S && cr2.get() == now {
                        st2.set((Phase::Moving, 0.0));
                        let at = if ram {
                            heard(now, now, BEHIND_DISTANCE)
                        } else {
                            heard(now, now, 0.5)
                        };
                        ctx.audio.play_at(cue, at, Bus::EFFECTS);
                    } else {
                        st2.set((phase, t));
                    }
                    None
                }
                Phase::Moving if t >= window + GRACE_S => {
                    st2.set((Phase::Again, 0.0));
                    ctx.audio.play(cues::IMPACT, Bus::EFFECTS);
                    ctx.rumble(hearken::rumble::Effect::thump(0.8));
                    Some(Reply::say(caught))
                }
                Phase::Again if t >= AGAIN_S => {
                    begin(ctx, &st2, &cr2, &en2, now);
                    None
                }
                _ => {
                    st2.set((phase, t));
                    None
                }
            }
        })
}
