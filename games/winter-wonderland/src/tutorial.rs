//! The tutorial: two gifts sorted on the first shift's belt, then one
//! letter answered at the Wish Desk, which ends it.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::desk_run::DeskRun;
use crate::mode::Mode;
use crate::sort_run::SortRun;
use crate::ID;

/// Gifts the lesson sorts before moving on.
const GIFTS: u32 = 2;

/// The first shift of Gift Sort.
pub fn belt() -> Live<SortRun> {
    let mut run = SortRun::new(Mode::Free, 1);
    run.lesson = true;
    Live::new(run)
}

/// The first stack at the Wish Desk.
pub fn desk() -> Live<DeskRun> {
    let mut run = DeskRun::new(Mode::Free, 1);
    run.lesson = true;
    Live::new(run)
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, belt(), desk())
}

/// The tutorial on `belt` and `desk`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, belt: Live<SortRun>, desk: Live<DeskRun>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, p, rep, s, h) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Primary),
        k(ParlorAction::Repeat),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );

    // The wishes are said in the step, and the belt cannot start until
    // they have been said: the run's speech hold covers the lesson's
    // opening line and this prompt.
    let wishes = belt.with(|s| s.wishes(ctx));
    let brief_prompt = format!(
        "First up is Gift Sort. Here is who is waiting, and how each wish sounds inside a box. {wishes} {} to start the belt.",
        ctx.control_prompt(ParlorAction::Primary)
    );
    let held = belt.clone();
    let brief = belt
        .step(brief_prompt, |s: &SortRun, _| {
            // Done once the first gift has landed, so the next prompt's
            // "Shake it now" comes with a gift there to shake.
            (s.playing() && s.shift().gift.is_some())
                .then(|| "The belt is running. A gift has landed.".to_string())
        })
        .teaches(&[ParlorAction::Primary])
        .start(move |_| held.with_mut(|s| s.lesson_prompt()));

    // The gift waits on the belt while this is said, then rides its whole
    // way.
    let held = belt.clone();
    let shake = belt
        .step(
            format!(
                "{} shakes the box so you can tell what is inside. Try shaking it now.",
                sentence_start(&p)
            ),
            |s: &SortRun, _| {
                s.shift()
                    .gift
                    .as_ref()
                    .is_some_and(|g| g.shakes > 0)
                    .then(|| MATCHED.to_string())
            },
        )
        .teaches(&[ParlorAction::Primary])
        .start(move |_| held.with_mut(|s| s.lesson_prompt()));

    const MATCHED: &str = "Now match that gift to a wish.";
    let sort_prompt = format!(
        "{} sends the gift to the person on your left, and {r} to the person on your right. A bright bell chime means it reached the right person. {} repeats the wishes. Sort {GIFTS} gifts.",
        sentence_start(&l),
        sentence_start(&rep)
    );
    // The shaken gift waits on the belt while this is said, then rides its
    // whole way.
    let held = belt.clone();
    let sort = belt
        .step(sort_prompt, |s: &SortRun, _| {
            (s.shift().sorted >= GIFTS).then(|| format!("{GIFTS} gifts sorted."))
        })
        .teaches(&[
            ParlorAction::Left,
            ParlorAction::Right,
            ParlorAction::Repeat,
        ])
        .start(move |_| held.with_mut(|s| s.lesson_prompt()));

    let open = desk
        .step(
            format!(
                "Next is the Wish Desk. {} opens the first letter.",
                sentence_start(&p)
            ),
            |s: &DeskRun, _| {
                s.playing()
                    .then(|| format!("The first letter is open. {}", s.letter_text()))
            },
        )
        .teaches(&[ParlorAction::Primary]);
    let press_rep = if ctx.uses_touch() {
        rep.clone()
    } else {
        format!("press {}", sentence_start(&rep))
    };
    let find = desk.step(
        format!(
            "{} and {r} walk along the shelf, and {} shakes the box in front of you. Find the box that matches the wish, or {press_rep} to read the letter again.",
            sentence_start(&l),
            sentence_start(&p),
        ),
        |s: &DeskRun, _| {
            let st = s.stack();
            st.answer()
                .is_some_and(|a| a == st.at && st.shelf[a].shakes > 0)
                .then(|| "That is the one.".to_string())
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right, ParlorAction::Repeat])
    .skip_when(wrapped_one(&desk));
    let wrap = desk
        .step(
            crate::touch::words(
                ctx,
                format!("Hold {p} to wrap it, until the stamp comes down."),
            ),
            |s: &DeskRun, _| {
                (s.stack().answered() >= 1).then(|| "Wrapped and stamped.".to_string())
            },
        )
        .teaches(&[ParlorAction::Primary])
        .skip_when(wrapped_one(&desk));

    let status = desk.step_press(
        format!("{} reports your status. Press it now.", sentence_start(&s)),
        ParlorAction::Status,
    );
    let hint = desk.step_press(
        format!("{} gives a hint. Press it now.", sentence_start(&h)),
        ParlorAction::Hint,
    );

    Lesson::new(
        ID,
        "Winter Wonderland",
        "It is the busy season at the toy workshop",
    )
    .step(brief)
    .step(shake)
    .step(sort)
    // Wrapping the first letter is the last step, so the tutorial ends on
    // it: S and H come while the letter is open.
    .step(open)
    .step(status)
    .step(hint)
    .step(find)
    .step(wrap)
}

/// Whether the first letter is already wrapped, as it can be while S and H
/// are asked for: then nothing is left to find or wrap, and the tutorial
/// ends.
fn wrapped_one(desk: &Live<DeskRun>) -> impl FnMut(&mut Ctx<Parlor>) -> bool + 'static {
    let desk = desk.clone();
    move |_| desk.with(|s| s.stack().answered() >= 1)
}
