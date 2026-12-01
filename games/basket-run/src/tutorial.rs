//! The tutorial: an egg caught and banked in the practice lanes, where
//! nothing costs a basket.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::rules::Mode;
use crate::run::{Launch, RunScreen};
use crate::ID;

/// The practice lanes: slow, every kind explained as it first falls.
pub fn lanes() -> Live<RunScreen> {
    let launch = Launch {
        mode: Mode::Practice,
        seed: Some(3),
    };
    let mut screen = RunScreen::new(launch, None);
    screen.in_lesson = true;
    Live::new(screen)
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, lanes())
}

/// The tutorial on `lanes`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, lanes: Live<RunScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, bank, cart, s, h) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );

    let catch = lanes
        .step(
            format!(
                "{} and {r} move you one lane at a time. An egg is falling with a soft whistle. Step into its lane and stay there until it lands.",
                sentence_start(&l)
            ),
            {
                let mut cracks = 0;
                move |s: &RunScreen, ctx: &mut Ctx<Parlor>| {
                    if s.run.caught_total >= 1 {
                        return Some("Caught. A woody thump means it is in your basket.".to_string());
                    }
                    if s.run.cracks_total > cracks {
                        cracks = s.run.cracks_total;
                        ctx.say_queued("A crunchy crack means it broke on the grass. Step into the whistle's lane before it lands.");
                    }
                    None
                }
            },
        )
        .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    let bank_prompt = if ctx.uses_touch() {
        format!(
            "Now bank your eggs at the cart. {} rings its bell so you can find it. Step into its lane, then {bank}.",
            cart.to_lowercase()
        )
    } else {
        format!(
            "Now bank your eggs at the cart. {} rings its bell so you can find it. Step into its lane, then press {bank}.",
            sentence_start(&cart)
        )
    };
    let banked = lanes
        .step(bank_prompt, |s: &RunScreen, _| {
            (s.run.banked_total >= 1).then(|| "Banked.".to_string())
        })
        .teaches(&[ParlorAction::Secondary, ParlorAction::Primary]);

    let status = lanes.step_press(
        format!(
            "{} gives your lane and what lands next. Press it now.",
            sentence_start(&s)
        ),
        ParlorAction::Status,
    );
    let hint = lanes.step_press(
        format!("{} gives a hint. Press it now.", sentence_start(&h)),
        ParlorAction::Hint,
    );

    Lesson::new(
        ID,
        "Basket Run",
        "It is Easter morning, and eggs are tumbling down from the trees over the meadow",
    )
    .step(catch)
    .step(banked)
    .step(status)
    .step(hint)
}
