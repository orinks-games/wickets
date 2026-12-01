//! The tutorial: the first two practice pools, an anemone and a shy crab.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::outing::{outing_for, OutingScreen};
use crate::rules::{Lean, Mode, Species};
use crate::ID;

/// The practice pools, with no tide.
pub fn pools() -> Live<OutingScreen> {
    Live::new(OutingScreen::new(outing_for(Mode::Practice), None).in_lesson())
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, pools())
}

/// The tutorial on `pools`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, pools: Live<OutingScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
    );

    let lean = pools
        .step(
            format!(
                "{} leans in close to the water, and {d} steps back. Lean in close now.",
                sentence_start(&u)
            ),
            |s: &OutingScreen, _| (s.outing.lean == Lean::In).then(String::new),
        )
        .teaches(&[ParlorAction::Up, ParlorAction::Down]);

    let gather = pools
        .step(
            format!(
            "An anemone lives in this pool. Its call is {}. {} right after it calls to gather it.",
            Species::Anemone.sound_words(),
            ctx.control_prompt(ParlorAction::Primary)
        ),
            |s: &OutingScreen, _| {
                s.outing
                    .gathered
                    .contains(&Species::Anemone)
                    .then(|| "You gathered the anemone.".to_string())
            },
        )
        .teaches(&[ParlorAction::Primary]);

    let shy = pools.step(
        format!(
            "{} and {r} walk from pool to pool. A shy crab lives in the pool to your right. It hides when you lean in: keep still until two soft rising notes say it is back. Then gather it at its call, {}.",
            sentence_start(&l),
            Species::Crab.sound_words()
        ),
        |s: &OutingScreen, _| {
            s.outing
                .gathered
                .contains(&Species::Crab)
                .then(|| "You gathered the crab.".to_string())
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    Lesson::new(
        ID,
        "Tide Pools",
        "The tide is out and rock pools stretch along the shore in front of you",
    )
    .step(lean)
    .step(gather)
    .step(shy)
}
