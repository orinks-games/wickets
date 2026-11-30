//! The tutorial: a short hall with no taper, walked and lit by ear.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::play::Round;
use crate::rules::{Alcove, Layout, Side};
use crate::ID;

/// The tutorial's hall.
pub const LESSON_HALL: Layout = Layout {
    length: 6,
    out: 3,
    taper: None,
    draughts: 0,
};

/// The tutorial hall's seed: its first lamp out is two steps in, so the
/// walk step waits for the player to walk.
const LESSON_SEED: u64 = 2;

/// The hall the lesson walks.
pub fn hall() -> Live<Round> {
    Live::new(Round::lesson_hall(LESSON_HALL, LESSON_SEED))
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, hall())
}

/// Whether a lamp that is out is at the player's step.
fn beside_out(r: &Round) -> bool {
    Side::BOTH
        .into_iter()
        .any(|side| r.hall.alcove(r.hall.pos, side) == Alcove::Out)
}

/// The tutorial on `hall`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, hall: Live<Round>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (up, down, left, right) = (
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Left),
        k(ParlorAction::Right),
    );
    let (p, s, r, h) = (
        k(ParlorAction::Primary),
        k(ParlorAction::Status),
        k(ParlorAction::Repeat),
        k(ParlorAction::Hint),
    );

    let walk = hall.step(
        format!(
            "You are standing at the lobby end of the Long Hall, with a wall on either side. {} walks toward the far wall and {down} walks back, one footstep on the boards at a time. An unlit lamp is a thin whistle of draught across empty glass, louder as you come near. There is one ahead of you, so walk down the hall until it is right beside you.",
            sentence_start(&up)
        ),
        |r: &Round, _| beside_out(r).then(|| "You are right beside an unlit lamp.".to_string()),
    )
    .teaches(&[ParlorAction::Up, ParlorAction::Down]);
    let light = hall.step(
        format!(
            "{} reaches to the left wall and {right} reaches to the right. Reach toward the whistling wall to light the lamp. A match strike flaring into a glass ting means it is lit. One dull knock means a bare wall: reach to the other side.",
            sentence_start(&left)
        ),
        |r: &Round, _| (r.hall.lit >= 1).then(String::new),
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);
    let rest = hall.step(
        format!(
            "Now light the rest of the hall. A lit lamp flutters like a candle flame as you pass, and a soft felt knock means that lamp is lit already. {} points to the nearest unlit lamp, and {r} tells you what is at your current step.",
            sentence_start(&h)
        ),
        |r: &Round, _| (r.hall.out() == 0).then(String::new),
    )
    .teaches(&[ParlorAction::Hint, ParlorAction::Repeat]);

    Lesson::new(
        ID,
        "Lamplighter",
        "The lamps along the Long Hall have gone dark, and Mabel has handed you her old taper to light them back up",
    )
    .step(walk)
    .step(light)
    .step(rest)
    .outro(format!(
        "In the evening round, your taper burns while you work, and {p} lights it to start. Light every lamp before it burns down and every second left becomes a bonus point. If the taper runs out, Mabel lights you a fresh one so you can always finish. {} checks how many lamps are left, your step and your taper time.",
        sentence_start(&s)
    ))
}
