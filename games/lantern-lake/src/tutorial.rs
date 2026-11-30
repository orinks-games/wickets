//! The tutorial: the two lanterns of the practice pond, gathered by ear.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::rules::Mode;
use crate::screens::{Launch, RunScreen};
use crate::ID;

/// The practice pond. Heading home is kept back: the lesson ends with the
/// second lantern, before the night is summed up.
pub fn pond() -> Live<RunScreen> {
    let launch = Launch {
        mode: Mode::Pond,
        seed: Some(1),
    };
    Live::new(RunScreen::new(launch, None)).guard(|_, ctx, event| {
        (ctx.action_for(event) == Some(ParlorAction::Secondary))
            .then(|| "Stay out a little longer: a lantern is still on the lake.".to_string())
    })
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, pond())
}

/// The tutorial on `pond`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, pond: Live<RunScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
    );

    let paddle = pond.step(
        format!(
            "{} paddles straight ahead toward the first lantern. {}, and use {d} to slow the canoe down. Each lantern rings its bell from where it floats, faster as you get near. Water rushes past the hull louder the faster you go.",
            sentence_start(&u),
            ctx.keys_or_touch("Hold it to keep moving", "Swipe up and hold to keep moving"),
        ),
        |s: &RunScreen, _| {
            // The game says the lantern is gathered.
            (s.lake().gathered >= 1).then(String::new)
        },
    )
    .teaches(&[ParlorAction::Up, ParlorAction::Down]);

    let turn = pond.step(
        format!(
            "{} and {r} turn the canoe: {}. The second lantern sits off to your right, so turn until it is straight ahead and paddle over to gather it.",
            sentence_start(&l),
            ctx.keys_or_touch(
                "tap to turn a little, or hold to keep turning",
                "flick to turn a little, or swipe and hold to keep turning",
            ),
        ),
        |s: &RunScreen, _| {
            (s.lake().gathered >= 2).then(String::new)
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    Lesson::new(
        ID,
        "Lantern Lake",
        "You are out in a canoe on a night lake, gathering drifting lanterns to build the night's song. There is no timer here, and you can start on the practice pond to get the feel of paddling",
    )
    .step(paddle)
    .step(turn)
    .outro(
        format!(
            "Frogs and other creatures stay in the same spots all night to serve as your landmarks, and reeds brushing the canoe mean you have reached the shore. {}",
            ctx.keys_or_touch(
                "Press F1 anytime to review your controls.",
                "Flick up with two fingers anytime to review your controls.",
            )
        ),
    )
}
