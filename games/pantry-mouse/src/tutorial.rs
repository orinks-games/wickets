//! The tutorial: crumbs and a freeze in the practice pantry, where the one
//! slow cat costs no whiskers.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::play::{frozen_words, Mode, Play};
use crate::rules::CRUMB_POINTS;
use crate::ID;

/// Crumbs the lesson eats before it moves on to the cat.
const CRUMBS: u32 = 3;

/// The practice pantry.
pub fn pantry() -> Live<Play> {
    Live::new(Play::with_seed(Mode::Practice, 5))
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, pantry())
}

/// The tutorial on `pantry`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, pantry: Live<Play>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d, h, s) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Hint),
        k(ParlorAction::Status),
    );
    let prompt = |a| ctx.control_prompt(a);
    let (sniff, freeze_now) = (
        prompt(ParlorAction::Primary),
        prompt(ParlorAction::Secondary),
    );
    // How long the cat wanders off the scent while the freeze step is read.
    const LESSON_GRACE_MS: u32 = 8000;
    // Freezes left when the freeze step opens: one used in the crumb step
    // must not pass it.
    let freezes = Rc::new(Cell::new(0));
    let at_start = Rc::clone(&freezes);

    let mut start = None;
    let walk = pantry
        .step(
            format!(
                "Move one cell at a time with {l}, {r}, {u}, and {d}. A soft tap on the boards is a step, and a dull thud is a wall. Take a step now."
            ),
            move |p: &Play, _| {
                let from = *start.get_or_insert(p.run.mouse);
                (p.run.mouse != from).then(String::new)
            },
        )
        .teaches(&[
            ParlorAction::Left,
            ParlorAction::Right,
            ParlorAction::Up,
            ParlorAction::Down,
        ]);
    let sniffing = pantry.step_press(
        format!(
            "{sniff} to sniff out the nearest crumbs: each tiny bright tick is a crumb, from its direction, nearest first. Sniff now."
        ),
        ParlorAction::Primary,
    );
    let hint = pantry.step_press(
        format!(
            "{} points toward a safe crumb. Press it now.",
            sentence_start(&h)
        ),
        ParlorAction::Hint,
    );
    // Only crumbs eaten once the step begins count.
    let mut from = None;
    let crumbs = pantry.step(
        format!("A quick crunch means you ate a crumb. Go eat {CRUMBS} crumbs."),
        move |p: &Play, _| {
            let base = *from.get_or_insert(p.run.eaten);
            (p.run.eaten >= base + CRUMBS)
                .then(|| format!("{CRUMBS} crumbs eaten, worth {CRUMB_POINTS} points each."))
        },
    );

    let freeze = pantry.step(
        format!(
            "Track the cat as it prowls nearby. The ginger cat has a bell on its collar, and the tabby pads softly. A short rising meow from the cat's side means it is within 2 steps. A pounce and a squeak means a cat caught you. {freeze_now} to freeze in place for 3 seconds so the nearest cat loses your scent. An indrawn breath means you froze, and a soft breath out means you can move again. Try freezing now."
        ),
        move |p: &Play, _| {
            // The game keeps quiet on this step, so the line is said once.
            (p.run.freezes < at_start.get()).then(|| frozen_words(p.run.freezes))
        },
    );
    let watch = pantry.clone();
    let freeze = freeze.teaches(&[ParlorAction::Secondary]).start(move |_| {
        watch.with_mut(|p| {
            p.lesson_says_freeze = true;
            // Freezes spent while eating would leave nothing to practise.
            p.run.freezes = p.run.freezes.max(1);
            // Send the cat home, off the scent while the step is read, so
            // the lesson is heard before it can arrive.
            let mouse = p.run.mouse;
            for cat in &mut p.run.cats {
                if cat.den != mouse {
                    cat.pos = cat.den;
                    cat.heading = None;
                }
                cat.lost = LESSON_GRACE_MS.div_ceil(crate::rules::STEP_MS);
            }
            freezes.set(p.run.freezes);
        })
    });

    let status = pantry.step_press(
        format!(
            "{} tells you where every cat is. Press it now.",
            sentence_start(&s)
        ),
        ParlorAction::Status,
    );

    Lesson::new(
        ID,
        "Pantry Mouse",
        "You are a mouse sneaking through a farmhouse pantry at night",
    )
    .step(walk)
    .step(sniffing)
    .step(hint)
    .step(crumbs)
    .step(freeze)
    .step(status)
}
