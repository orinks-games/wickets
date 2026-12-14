//! The tutorial: the two lanterns of the practice pond, gathered by ear.

use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::rules::Mode;
use crate::screens::{keys, paddle_line, turn_line, Launch, RunScreen};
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
    let k = keys(ctx);
    let paddle = paddle_line(ctx, &k);
    let d = &k.back;
    let paddle = pond
        .step(
            format!("{paddle} Use {d} to slow down. Paddle to the first lantern's bell."),
            |s: &RunScreen, _| {
                // The game says the lantern is gathered.
                (s.lake().gathered >= 1).then(String::new)
            },
        )
        .teaches(&[ParlorAction::Up, ParlorAction::Down]);

    let turn = turn_line(ctx, &k);
    let turn = pond.step(
        format!(
            "{turn} The next lantern is to your right. Turn until it is straight ahead, and paddle to it."
        ),
        |s: &RunScreen, _| {
            (s.lake().gathered >= 2).then(String::new)
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    Lesson::new(ID, "Lantern Lake", "You are out in a canoe on a night lake")
        .step(paddle)
        .step(turn)
}
