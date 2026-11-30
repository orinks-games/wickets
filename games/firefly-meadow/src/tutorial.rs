//! The tutorial: the real practice patch, one skill at a time.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::evening::{heads_home, plan_for, EveningScreen, Mode};
use crate::ID;

const SEED: u64 = 5;

/// The practice patch the lesson runs.
pub fn patch(ctx: &mut Ctx<Parlor>) -> Live<EveningScreen> {
    let plan = plan_for(ctx, Mode::Practice);
    // Heading home is kept back: the lesson ends before the evening is
    // summed up.
    let mut screen = EveningScreen::new(ctx, plan, Mode::Practice, SEED);
    // The lesson's own steps say when a firefly is in reach.
    screen.taught_already(&["near"]);
    Live::new(screen).guard(|_, _, event| {
        heads_home(event)
            .then(|| "Stay out a little longer: the lesson ends in the meadow.".to_string())
    })
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let patch = patch(ctx);
    lesson_on(ctx, patch)
}

/// The tutorial on `patch`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, patch: Live<EveningScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d, p, t) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
    );
    let start = patch.with(|s| s.evening.pos);

    // Walking and reach in one step: the walk is toward the firefly, so
    // reaching it never comes before it is taught.
    let walk = patch.step(
        format!(
            "{}, {d}, {l}, and {r} walk one step at a time, with {u} always north. A firefly is drifting out in the meadow. Walk toward it until a soft hum says it is close enough to catch.",
            sentence_start(&u)
        ),
        move |s: &EveningScreen, _| {
            let (x, y) = s.evening.pos;
            let walked = (x - start.0).abs() + (y - start.1).abs() >= 1.0;
            (walked && s.evening.in_reach()).then(|| "In reach.".to_string())
        },
    )
    .teaches(&[
        ParlorAction::Up,
        ParlorAction::Down,
        ParlorAction::Left,
        ParlorAction::Right,
    ]);

    let catch = patch.step(
        format!(
            "{} catches a firefly in reach, as long as it is glowing. {} right as the firefly lights up. A glassy clink means it is in your jar. A soft puff means it was dark: wait for its glow and try again.",
            sentence_start(&p),
            if ctx.uses_touch() { ctx.control_prompt(ParlorAction::Primary) } else { "Press it".to_string() }
        ),
        // The meadow says what was caught; the lesson goes on without a
        // second line.
        |s: &EveningScreen, _| (s.evening.caught >= 1).then(String::new),
    )
    .teaches(&[ParlorAction::Primary]);

    let release = patch.step(
        format!(
            "{} sets the fireflies in your jar free. A rising shimmer means they fly up, ringing their notes together as a chord. Release your jar now.",
            sentence_start(&t)
        ),
        |s: &EveningScreen, _| (s.evening.releases >= 1).then(String::new),
    )
    .teaches(&[ParlorAction::Secondary]);

    Lesson::new(
        ID,
        "Firefly Meadow",
        "Wander a meadow at dusk and catch blinking fireflies in your jar. Nothing here can go wrong. Try it out on the practice patch.",
    )
    .step(walk)
    .step(catch)
    .step(release)
    .outro(format!("Some species flash two or three times in a row, so {} once for every flash. A light tick means one flash answered, and a falling sigh means the blink ended before you answered them all. Your jar holds 6 fireflies, and named chords are saved in your journal. Pick Play to walk the home meadow.", crate::evening::press(ctx, ParlorAction::Primary)))
}
