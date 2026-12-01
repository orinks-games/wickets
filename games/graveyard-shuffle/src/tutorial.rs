//! The tutorial: the real practice room, where the song waits for each
//! monster's move.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::play::{Floor, Mode};
use crate::ID;

/// Brings up the zombie, the skeleton and the mummy, in that order, first.
pub const SEED: u64 = 12;
/// Steps the lesson asks for while the song waits.
pub const STEPS: u32 = 4;

/// The practice room the lesson runs.
pub fn room(ctx: &mut Ctx<Parlor>) -> Live<Floor> {
    Live::new(Floor::with_seed(ctx, Mode::Practice(0), SEED))
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let room = room(ctx);
    lesson_on(ctx, room)
}

/// The tutorial on `room`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, room: Live<Floor>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (u, d, p) = (
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Primary),
    );

    let start = room
        .step(
            format!(
                "{} starts the song. Four knocks on a coffin lid count you in. {}",
                sentence_start(&p),
                ctx.keys_or_touch(
                    "Press it whenever you are ready.",
                    "Start whenever you are ready."
                )
            ),
            |f: &Floor, _| {
                f.run
                    .dance
                    .music_started()
                    .then(|| "Here comes the band.".to_string())
            },
        )
        .teaches(&[ParlorAction::Primary]);

    let dance = room.step(
        format!(
            "Each monster calls one beat before its move. A low groan is the zombie: {d}. A rattle of bones is the skeleton: {u}. A dusty moan is the mummy: {p}. For now, the music waits for each move and names its key. Dance {STEPS} moves.",
        ),
        {
            let mut missed = 0;
            move |f: &Floor, ctx: &mut Ctx<Parlor>| {
                let t = f.run.dance.tally();
                if t.hits() >= STEPS || f.run.finished() {
                    return Some("Right on the beat is spot on, for 3 points.".to_string());
                }
                if t.missed > missed {
                    missed = t.missed;
                    ctx.say_queued("That was a stumble. Listen for the monster, then dance its move.");
                }
                None
            }
        },
    )
    .teaches(&[ParlorAction::Down, ParlorAction::Up]);

    let mut before = None;
    let in_time = room.step(
        "Now dance one in time: hit the next move right on its beat. A small spooky chime means spot on.",
        move |f: &Floor, _| {
            let t = f.run.dance.tally();
            let on_beat = t.hits() - t.waited;
            let start = *before.get_or_insert(on_beat);
            if on_beat > start {
                Some("In time.".to_string())
            } else {
                f.run
                    .finished()
                    .then(|| "That was the last move.".to_string())
            }
        },
    );

    Lesson::new(
        ID,
        "Graveyard Shuffle",
        "Doctor Volt's monster has sparked a midnight dance craze, and you are leading the graveyard floor.",
    )
    .step(start)
    .step(dance)
    .step(in_time)
}
