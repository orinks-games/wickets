//! The tutorial: the real practice room, where the song waits for each
//! monster's move.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::play::{Floor, Mode};
use crate::ID;

/// Brings up the zombie, the skeleton and the mummy, in that order, first.
pub const SEED: u64 = 12;
/// About how long a line takes to say.
fn speech_secs(text: &str) -> f64 {
    0.4 + text.chars().count() as f64 / 15.0
}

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

    let names = ctx.keys_or_touch("key", "gesture");
    let dance = room.step(
        format!(
            "Each monster calls one beat before its move. A low groan is the zombie: {d}. A rattle of bones is the skeleton: {u}. A dusty moan is the mummy: {p}. For now, the music waits for each move and names its {names}. Dance {STEPS} moves.",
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

    // The song keeps going from here, as in a real dance. Moves danced
    // before this step began do not count toward it.
    let before = Rc::new(Cell::new(None::<(u32, u32)>));
    let in_time_prompt = "Now dance one in time: hit the next move right on its beat. A small spooky chime means spot on.";
    let again = format!(
        "The song is over. No move in time yet. {} starts it again.",
        sentence_start(&p)
    );
    let (live_room, at_start) = (room.clone(), Rc::clone(&before));
    let in_time = room
        .step_mut(
            in_time_prompt,
            move |f: &mut Floor, ctx: &mut Ctx<Parlor>| {
                let t = f.run.dance.tally();
                let on_beat = t.hits() - t.waited;
                let (start, missed) = before.get().unwrap_or((on_beat, t.missed));
                before.set(Some((start, missed)));
                if on_beat > start {
                    return Some("In time.".to_string());
                }
                if f.run.finished() {
                    f.song_again(ctx);
                    before.set(Some((0, 0)));
                    ctx.say_queued(again.clone());
                    return None;
                }
                if t.missed > missed {
                    before.set(Some((start, t.missed)));
                    ctx.say_queued("Dance the next move right on its beat, after its call.");
                }
                None
            },
        )
        .start(move |ctx| {
            live_room.with_mut(|f| {
                f.run.dance.practice = false;
                let t = f.run.dance.tally();
                at_start.set(Some((t.hits() - t.waited, t.missed)));
                f.count_in_after(ctx, speech_secs(in_time_prompt));
            })
        });

    Lesson::new(
        ID,
        "Graveyard Shuffle",
        "Doctor Volt's monster has sparked a midnight dance craze, and you are leading the graveyard floor.",
    )
    .step(start)
    .step(dance)
    .step(in_time)
}
