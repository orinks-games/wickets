//! The tutorial: crumbs and a freeze in the practice pantry, where the one
//! slow cat costs no whiskers.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::play::{frozen_words, Mode, Play};
use crate::rules::CRUMB_POINTS;
use crate::{sound, ID};

/// About how long a line takes to say.
fn speech_secs(text: &str) -> f64 {
    0.4 + text.chars().count() as f64 / 15.0
}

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
                "Move one step at a time with {l}, {r}, {u}, and {d}. A dull thud is a wall. Take a step now."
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
            "{sniff} to sniff for crumbs: each tiny bright tick is a crumb, from its direction. Sniff now."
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

    let freeze_prompt = format!(
        "A cat is near. A short rising meow means it is within 2 steps. {freeze_now} to freeze, and the cat loses your scent. Freeze now."
    );
    // The meow plays from the cat once the line is read, and again when
    // the step is heard again.
    let meow_in = Rc::new(Cell::new(None::<f64>));
    let meow_wait = speech_secs(&freeze_prompt);
    let freeze = pantry.step(
        freeze_prompt,
        {
            let mut at = None;
            let not_yet = format!("Not a step now. {freeze_now} to freeze.");
            move |p: &Play, ctx: &mut Ctx<Parlor>| {
                // The game keeps quiet on this step, so the line is said once.
                if p.run.freezes < at_start.get() {
                    return Some(frozen_words(p.run.freezes));
                }
                // A step in place of the freeze: say what to press.
                if at.replace(p.run.mouse).is_some_and(|was| was != p.run.mouse) {
                    ctx.say_queued(not_yet.clone());
                }
                None
            }
        },
    );
    let watch = pantry.clone();
    let cat_at = pantry.clone();
    let (meow_start, meow_tick) = (Rc::clone(&meow_in), meow_in);
    let freeze = freeze
        .tick(move |ctx, dt| {
            let left = meow_tick.get()? - dt;
            if left > 0.0 {
                meow_tick.set(Some(left));
                return None;
            }
            meow_tick.set(None);
            // From the cat's side, as near as a real warning: 2 steps.
            let at = cat_at.with(|p| p.run.cats.first().map(|c| (p.run.mouse, c.pos)));
            if let Some((m, c)) = at {
                let (x, y) = (m.x + (c.x - m.x).clamp(-2, 2), m.y + (c.y - m.y).clamp(-2, 2));
                sound::play_at(ctx, sound::CAT_CLOSE, x, y);
            }
            None
        });
    let freeze = freeze.teaches(&[ParlorAction::Secondary]).start(move |_| {
        meow_start.set(Some(meow_wait));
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
