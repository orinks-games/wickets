//! The tutorial: the real practice street, one skill at a time.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::dance::{DanceScreen, Launch, Mode};
use crate::rules::{Dance, Mark, Street};
use crate::streets::PRACTICE;
use crate::ID;

/// The lesson's street: the practice street, long enough to learn on.
const LESSON_STREET: Street = Street {
    bars: 64,
    ..PRACTICE
};
const SEED: u64 = 8;
/// Beats in a row the first step asks for.
pub const FOLLOW: u32 = 4;

/// The practice street the lesson runs.
pub fn street() -> Live<DanceScreen> {
    let mut screen = DanceScreen::new(Launch {
        mode: Mode::Practice,
        seed: SEED,
    });
    screen.dance = Dance::new(LESSON_STREET, SEED);
    // The head starts away from the pearl, and away from the lane it moves
    // to first, so following it always takes a step.
    let pearl = screen.dance.pearl;
    let first_move = screen.dance.plan.marks.iter().find_map(|m| match m.mark {
        Mark::Pearl { lane } => Some(lane),
        _ => None,
    });
    screen.dance.lane = (0..LESSON_STREET.lanes)
        .find(|&l| l != pearl && Some(l) != first_move)
        .unwrap_or(if pearl == 0 { 1 } else { pearl - 1 });
    screen.lesson = true;
    Live::new(screen)
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, street())
}

/// The tutorial on `street`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, street: Live<DanceScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, p, t) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
    );

    let follow = street.step(
        format!(
            "{} and {r} move the dragon's head one lane at a time. The pearl shimmers ahead of you. A bright chime means it moved, and a soft high ping means you reached it. {} names its lane. Stay with the pearl for {FOLLOW} beats in a row.",
            sentence_start(&l),
            t
        ),
        |s: &DanceScreen, _| {
            (s.steps > 0 && s.dance.combo >= FOLLOW).then(|| {
                format!(
                    "{FOLLOW} beats in a row."
                )
            })
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right, ParlorAction::Secondary]);

    // Only a rear after this step begins counts: one on an early gong,
    // before the step was taught, would end it as soon as it opened.
    let before = Rc::new(Cell::new(0));
    let (at_start, gong_street) = (Rc::clone(&before), street.clone());
    let gong_prompt = if ctx.uses_touch() {
        format!(
            "A drum roll means a gong strikes in 2 beats. {} right on the gong to rear the dragon up, with the second tap on the gong. Rear up on the next gong.",
            ctx.control_prompt(ParlorAction::Primary)
        )
    } else {
        format!(
            "A drum roll means a gong strikes in 2 beats. Press {} right on the gong to rear the dragon up. Rear up on the next gong.",
            sentence_start(&p)
        )
    };
    let gong = street
        .step(gong_prompt, {
            let mut gongs = None;
            move |s: &DanceScreen, ctx: &mut Ctx<Parlor>| {
                if s.dance.perfect + s.dance.good > before.get() {
                    return Some(
                        "A rear on the gong."
                            .to_string(),
                    );
                }
                let was = *gongs.get_or_insert(s.dance.gongs);
                if s.dance.gongs > was {
                    gongs = Some(s.dance.gongs);
                    ctx.say_queued("A dull wooden knock means the gong passed without a rear. Wait for the drum roll, then rear up as the gong strikes.");
                }
                None
            }
        })
        .start(move |_ctx| gong_street.with(|s| at_start.set(s.dance.perfect + s.dance.good)))
        .teaches(&[ParlorAction::Primary]);

    let ahead = street.step_press(
        format!(
            "{} lists what is coming down the street. Press it now.",
            sentence_start(&u)
        ),
        ParlorAction::Up,
    );

    Lesson::new(
        ID,
        "Dragon Dance",
        "You are at the head of a long paper dragon in a street parade, and the rest of the dragon follows wherever you lead.",
    )
    .step(follow)
    .step(gong)
    .step(ahead)
}
