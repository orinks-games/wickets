//! The tutorial: push off, take a lantern, keep clear of a drift and land
//! a spin, on the practice pond where nothing is scored.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use std::cell::Cell;
use std::rc::Rc;

use crate::play::{Mode, SkateScreen, SPIN_GESTURE};
use crate::rules::nearest_lane;
use crate::ID;

/// The practice pond, going round again for as long as the lesson needs.
pub fn pond(ctx: &mut Ctx<Parlor>) -> Live<SkateScreen> {
    Live::new(SkateScreen::with_seed(ctx, Mode::Practice, 7).laps())
}

pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let p = pond(ctx);
    lesson_on(ctx, p)
}

/// The tutorial on `pond`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, pond: Live<SkateScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, go, s, h) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Primary),
        k(ParlorAction::Status),
        sentence_start(&k(ParlorAction::Hint)),
    );
    let touch = ctx.uses_touch();
    let lean = if touch {
        if parlor_core::actions::default_touch_lr(ctx) {
            "Swipe and hold left or right to lean across the five lanes. A flick moves you one lane."
                .to_string()
        } else {
            let hl = parlor_core::actions::touch_hold_name(ctx, ParlorAction::Left);
            let hr = parlor_core::actions::touch_hold_name(ctx, ParlorAction::Right);
            format!(
                "{} or {hr} to lean across the five lanes.",
                sentence_start(&hl)
            )
        }
    } else {
        format!("Hold {l} or {r} to lean across the five lanes.")
    };
    let push = pond
        .step(
            format!(
                "{} pushes off onto the ice. Push off now.",
                sentence_start(&go)
            ),
            |s: &SkateScreen, _| s.skate.started().then(String::new),
        )
        .teaches(&[ParlorAction::Primary]);
    let mut start_lane = None;
    let leaning = pond
        .step(
            format!("{lean} Lean into another lane now."),
            move |s: &SkateScreen, _| {
                let now = s.skate.lane();
                (now != *start_lane.get_or_insert(now)).then(String::new)
            },
        )
        .teaches(&[ParlorAction::Left, ParlorAction::Right]);
    let lantern = pond.step(
        "A lantern lights ahead of you with a soft bell in its lane, and a crackling flame comes toward you. Line up in its lane as it reaches you to take it. A bright chime means you took it, and a low falling note behind you means you missed it. Take a lantern.",
        |s: &SkateScreen, _| (s.skate.tally.taken >= 1).then(|| "Taken.".to_string()),
    );
    let line = pond.step(
        "Taking lanterns one after another builds a line, adding 1 more point each time up to 5 points. Take 3 lanterns in a row.",
        |s: &SkateScreen, _| (s.skate.line >= 3).then(|| "A line of 3.".to_string()),
    );
    // Only a drift first heard after the step begins counts.
    let heard_before = Rc::new(Cell::new(u32::MAX));
    let drift = pond
        .step(
            "Snow drifts sit on the ice between some lanterns, slowing you down and breaking your line if you hit them. A drift ahead is soft blown snow coming toward you, and a soft crunch and a slide means you skated into it. Lean around the next drift you meet.",
            {
                let before = Rc::clone(&heard_before);
                // Whether each drift, as first heard, was named for the
                // skater's own lane: only clearing one of those counts.
                let (mut heard, mut mine, mut hit) = (None::<u32>, false, None::<u32>);
                move |s: &SkateScreen, ctx: &mut Ctx<Parlor>| {
                    let t = &s.skate.tally;
                    let hits = *hit.get_or_insert(t.drifts);
                    if heard != Some(t.drifts_heard) {
                        heard = Some(t.drifts_heard);
                        mine = s.skate.patch_ahead().is_none_or(|i| {
                            nearest_lane(s.skate.course.patches[i].x) == s.skate.lane()
                        });
                    }
                    if t.drifts > hits {
                        hit = Some(t.drifts);
                        before.set(t.last_drift_cleared.max(before.get()));
                        ctx.say_queued("Into the drift. Lean out of its lane next time.");
                        return None;
                    }
                    if t.last_drift_cleared > before.get() {
                        if mine {
                            return Some("Clear of the drift.".to_string());
                        }
                        // It passed in another lane: wait for the next one.
                        before.set(t.last_drift_cleared);
                        ctx.say_queued("That drift was in another lane. Lean around the next one.");
                    }
                    None
                }
            },
        )
        .start({
            let pond = pond.clone();
            move |_| heard_before.set(pond.with(|s| s.skate.tally.drifts_heard))
        });
    // The partner's lane is safe: follow it once it moves.
    let partner_from = Rc::new(Cell::new(None::<i32>));
    let moved = Rc::new(Cell::new(false));
    let partner = pond.step(
        "Your partner skates just ahead in the safe lane: another pair of blades, a little ahead. Lean toward your partner.",
        move |s: &SkateScreen, _| {
            let theirs = nearest_lane(s.skate.partner_x());
            match partner_from.get() {
                None => partner_from.set(Some(theirs)),
                Some(l) if l != theirs => moved.set(true),
                _ => {}
            }
            (moved.get() && nearest_lane(s.skate.x) == theirs)
                .then(|| "With your partner.".to_string())
        },
    );
    let wind = if touch {
        format!(
            "{} until the spin is ready, then lift your finger before you wobble.",
            SPIN_GESTURE.instruction()
        )
    } else {
        format!("Hold {go}. A rising shimmer means the spin is ready: let go then. Hold too long and a scuffing stagger means you wobbled.")
    };
    let spin = pond.step(
        format!("Between lanterns you can spin for bonus points. {wind} A clean scrape and a ring means you landed it. Land a spin."),
        |s: &SkateScreen, _| (s.skate.tally.spins >= 1).then(|| "Landed.".to_string()),
    );
    let status = pond.step_press(
        format!(
            "{} checks nearby hazards, the next lantern, and your spot on the ice. Press it now.",
            sentence_start(&s)
        ),
        ParlorAction::Status,
    );
    let hint = pond.step_press(
        format!("{h} tells you which way to lean. Press it now."),
        ParlorAction::Hint,
    );
    let quiet = pond.clone();
    Lesson::new(ID, crate::NAME, "Glide across a frozen pond at night")
        .step(push)
        .step(leaning)
        .step(lantern)
        .step(line)
        .step(drift)
        .step(partner)
        .step(spin)
        .step(status)
        .step(hint)
        .on_exit(move |ctx| {
            quiet.with_mut(|s| s.silence(ctx));
        })
}
