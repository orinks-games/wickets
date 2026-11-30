//! The tutorial: the real practice field, one skill at a time.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::field::{Field, Launch, DRAW_GESTURE};
use crate::rules::Mode;
use crate::ID;

/// The practice field's seed in the lesson, so every player hears the
/// same first heart.
const SEED: u64 = 14;

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d, p, t) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Primary),
        k(ParlorAction::Secondary),
    );
    let h = k(ParlorAction::Hint);
    let field = Live::new(Field::new(Launch::seeded(Mode::Practice, SEED)).in_lesson());

    let mut turned = false;
    let touch = ctx.uses_touch();
    let turn_prompt = if touch {
        format!(
            "{} and {r} turn your bow 5 degrees at a time, turning the sky with you. Each tick is one step, and a knock means the bow is turned as far as it goes. Turn to one side, then {} to face straight ahead again.",
            sentence_start(&l),
            u.to_lowercase()
        )
    } else {
        format!(
            "{} and {r} turn your bow 5 degrees at a time, turning the sky with you. Each tick is one step, and a knock means the bow is turned as far as it goes. Turn to one side, then press {u} to face straight ahead again.",
            sentence_start(&l)
        )
    };
    let turn = field
        .step(turn_prompt, move |f: &Field, _| {
            if f.run.aim != 0.0 {
                turned = true;
            }
            (turned && f.run.aim == 0.0).then(|| "The bow faces straight ahead again.".to_string())
        })
        .teaches(&[ParlorAction::Left, ParlorAction::Right, ParlorAction::Up]);

    let draw_prompt = if touch {
        format!(
            "{} anywhere to draw the bowstring. The string creaks, rising as it comes back. A soft wooden click is full draw: let go then to loose an arrow. A dull flop means you let go too soon, and the arrow stays in your hand. Go ahead and fire one arrow.",
            DRAW_GESTURE.instruction()
        )
    } else {
        format!(
            "Hold {p} to draw the bowstring. The string creaks, rising as it comes back. A soft wooden click is full draw: let go then to loose an arrow. A dull flop means you let go too soon, and the arrow stays in your hand. {} eases the string without shooting. Go ahead and fire one arrow.",
            sentence_start(&d)
        )
    };
    let draw = field
        .step(draw_prompt, |f: &Field, _| {
            (f.run.tally.shots >= 1).then(|| "A twang and a whoosh: that is a shot.".to_string())
        })
        .teaches(&[ParlorAction::Primary, ParlorAction::Down]);

    let hit = field.step(
        format!(
            "A paper heart is drifting across the sky now, humming as it goes. Turn toward its hum, aim a little ahead of its drift, and shoot when your sights line up. {} names how far to turn to meet it. Try hitting one heart.",
            sentence_start(&h)
        ),
        {
            let mut shots = None;
            move |f: &Field, ctx: &mut Ctx<Parlor>| {
                if f.run.tally.hits >= 1 {
                    return Some("A pop and a chime: a hit.".to_string());
                }
                let was = *shots.get_or_insert(f.run.tally.shots);
                if f.run.tally.shots > was {
                    shots = Some(f.run.tally.shots);
                    ctx.say_queued("A far tap on the roof tiles is a miss. Turn toward the hum and try again.");
                }
                None
            }
        },
    )
    .teaches(&[ParlorAction::Hint]);

    Lesson::new(
        ID,
        "Cupid's Quiver",
        "You are standing on a rooftop at dusk with a bow in hand, while paper hearts drift across the evening sky. You will start on the practice field, with endless arrows.",
    )
    .step(turn)
    .step(draw)
    .step(hit)
    .outro(format!(
        "Hearts arrive in pairs of the same color, so hit both in a row for a sweetheart pair bonus. {} lists everything in the sky. Choose Play on the title to climb six rooftops, and check Help for the full scoring rules.",
        sentence_start(&t)
    ))
}
