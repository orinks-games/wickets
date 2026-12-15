//! The tutorial: tonight's sky, a star found by ear, the guide tone, and a
//! star traced.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::screens::{is_home, NightScreen};
use crate::sky::Body;
use crate::ID;

/// Tonight's sky, as a free night opens it. Enter, which heads home, is
/// kept back: the lesson ends before the night is summed up.
pub fn hill(ctx: &mut Ctx<Parlor>) -> Live<NightScreen> {
    Live::new(NightScreen::free(ctx).for_tutorial()).guard(|_, _, event| {
        is_home(event)
            .then(|| "Stay a little longer: the tutorial ends with a traced star.".to_string())
    })
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let hill = hill(ctx);
    lesson_on(ctx, hill)
}

/// The tutorial on `hill`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, hill: Live<NightScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d, p, t, s, h) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );

    let sweep = hill.step(
        format!(
            "{} and {r} move your listening point around the sky, and {u} and {d} raise and lower it. Stars chime from where they are: a higher chime is above you. {} tells you how far the next star is. Move onto a star.",
            sentence_start(&l),
            sentence_start(&h)
        ),
        {
            // The night may open on a star: only a star the player moves
            // onto counts.
            let mut start = None;
            move |s: &NightScreen, _| {
            let n = &s.night;
            if *start.get_or_insert(n.point()) == n.point() {
                return None;
            }
            // A faint star counts: it chimes like any other, and the
            // trace step says which stars belong to a pattern.
            match n.sky.object_at(n.point()).map(|o| o.body) {
                Some(Body::Star { .. }) => {
                    Some("You are on a star.".to_string())
                }
                Some(Body::Faint) => Some(
                    "You are on a faint star. It belongs to no pattern, but you found it."
                        .to_string(),
                ),
                _ => None,
            }
            }
        },
    )
    .teaches(&[
        ParlorAction::Left,
        ParlorAction::Right,
        ParlorAction::Up,
        ParlorAction::Down,
        ParlorAction::Hint,
    ]);

    let guide = hill.step(
        format!(
            "{} turns on a guide tone that pulses from the next star, faster as you near it. Turn it on now.",
            sentence_start(&t)
        ),
        // The game has just said "Guide tone on, toward …", so the step
        // ends without a line of its own.
        |s: &NightScreen, _| s.night.guide.then(String::new),
    )
    .teaches(&[ParlorAction::Secondary]);

    let press_p = if ctx.uses_touch() {
        p.clone()
    } else {
        format!("press {p}")
    };
    let trace = hill.step(
        format!(
            "Land on the star that is called next and {press_p} to trace it. Trace one star now."
        ),
        |s: &NightScreen, _| {
            (s.night.traced.values().sum::<usize>() >= 1).then(|| {
                "Trace every star of a pattern in order, and it goes into your star journal.".to_string()
            })
        },
    )
    .teaches(&[ParlorAction::Primary]);

    let status = hill.step_press(
        format!(
            "{} reports where your point is. Press it now.",
            sentence_start(&s)
        ),
        ParlorAction::Status,
    );

    Lesson::new(
        ID,
        "Stargazer",
        "You are lying back on a dark hilltop under the night sky",
    )
    .step(sweep)
    .step(guide)
    .step(trace)
    .step(status)
}
