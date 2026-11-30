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
            "{} and {r} sweep your listening point around the sky 5 degrees at a time, and {u} and {d} raise and lower it. Each step of the point clicks, a little higher in pitch the higher the point is. Stars chime from their side of the sky, louder for a brighter star, and a higher chime is above your point, a lower one below it. {} tells you the next star and how many steps away it is. Move until your point rests on a star.",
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
            "{} toggles the guide tone, which leads you straight toward the next star. It pulses from the next star's direction, faster as you near it. Try turning it on now.",
            sentence_start(&t)
        ),
        // The game has just said "Guide tone on, toward …", so the step
        // ends without a line of its own.
        |s: &NightScreen, _| s.night.guide.then(String::new),
    )
    .teaches(&[ParlorAction::Secondary]);

    let trace = hill.step(
        format!(
            "Every constellation has its stars in order, and the one you need is called next. Land on it and press {p} to trace it. Each traced star plays a note, and the notes climb as the trace goes on. If that star is not next, a not yet sound plays instead. Try tracing one star now."
        ),
        |s: &NightScreen, _| {
            (s.night.traced.values().sum::<usize>() >= 1).then(|| {
                "Trace every star of a pattern in order, and it goes into your star journal.".to_string()
            })
        },
    )
    .teaches(&[ParlorAction::Primary]);

    Lesson::new(
        ID,
        "Stargazer",
        "You are lying back on a dark hilltop under the night sky with no clock to worry about. Try out the basics under tonight's sky",
    )
    .step(sweep)
    .step(guide)
    .step(trace)
    .outro(format!(
        "The sky follows the real calendar, and more constellations rise as your journal grows. {} reports where your point is, and {}",
        sentence_start(&s),
        ctx.keys_or_touch("pressing Enter twice heads home.", "touching and holding twice heads home.")
    ))
}
