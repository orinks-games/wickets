//! The tutorial: walk the lane, sow and water a plot, and talk to a
//! settler, in a practice hamlet that is never kept.

use hearken::text::sentence_start;
use hearken::{Ctx, Key};
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::rules::{Hamlet, Place, Plot};
use crate::screen::{HamletScreen, TALK};
use crate::ID;

/// The practice hamlet.
pub fn practice() -> Live<HamletScreen> {
    Live::new(HamletScreen::new(Hamlet::practice(7), None))
}

pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, practice())
}

/// The tutorial on `hamlet`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, hamlet: Live<HamletScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (left, right, up, main, status, hint) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Primary),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );
    let name = hamlet.with(|s| {
        s.h.borrow()
            .settlers
            .first()
            .map(|s| s.name.clone())
            .unwrap_or_default()
    });
    let walk = hamlet
        .step(
            format!(
                "{} and {right} walk along the lane. Head past the green to the fields.",
                sentence_start(&left)
            ),
            |s: &HamletScreen, _| {
                let at = s.h.borrow().at;
                (at.place() == Place::Fields).then(String::new)
            },
        )
        .teaches(&[ParlorAction::Left, ParlorAction::Right]);
    let sow = hamlet
        .step(
            format!(
                "{} steps into the fields. Walk onto a dug plot and {} to sow a seed.",
                sentence_start(&up),
                ctx.keys_or_touch(&format!("press {main}"), &main),
            ),
            |s: &HamletScreen, _| {
                let h = s.h.borrow();
                h.plots
                    .iter()
                    .any(|p| matches!(p, Plot::Sown { .. }))
                    .then(String::new)
            },
        )
        .teaches(&[ParlorAction::Up, ParlorAction::Down, ParlorAction::Primary]);
    let water = hamlet.step(
        format!(
            "Freshly sown seeds need water. {} on that same plot waters it.",
            sentence_start(&main)
        ),
        |s: &HamletScreen, _| {
            let h = s.h.borrow();
            h.plots
                .iter()
                .any(|p| matches!(p, Plot::Sown { watered: true, .. }))
                .then(|| "Watered.".to_string())
        },
    );
    let talk = hamlet
        .step(
            format!(
                "{name} lives here too. Find {name} along the lane and {} to say hello.",
                ctx.keys_or_touch("press Enter", &TALK.spoken()),
            ),
            |s: &HamletScreen, _| {
                let h = s.h.borrow();
                h.settlers
                    .iter()
                    .any(|st| st.talked_today)
                    .then(|| "You said hello.".to_string())
            },
        )
        .teaches_keys(&[Key::Return, Key::KpEnter]);
    let check = hamlet.step_press(
        format!(
            "{} checks what needs attention. Press it now.",
            sentence_start(&status)
        ),
        ParlorAction::Status,
    );
    let ask = hamlet.step_press(
        format!(
            "{} suggests what to do next. Press it now.",
            sentence_start(&hint)
        ),
        ParlorAction::Hint,
    );
    let quiet = hamlet.clone();
    Lesson::new(
        ID,
        "Larkfield",
        "Larkfield starts as a quiet river hamlet, and you are its first farmer",
    )
    .step(walk)
    .step(sow)
    .step(water)
    .step(talk)
    .step(check)
    .step(ask)
    .on_exit(move |ctx| {
        quiet.with_mut(|s| s.silence(ctx));
    })
}
