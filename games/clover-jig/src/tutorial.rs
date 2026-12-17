//! The tutorial: the real practice room, where the tune waits for each
//! step.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::play::{Floor, Mode};
use crate::rules::Tally;
use crate::ID;

const SEED: u64 = 17;

/// About how long a line takes to say.
fn speech_secs(text: &str) -> f64 {
    0.4 + text.chars().count() as f64 / 15.0
}
/// Steps the lesson asks for.
pub const STEPS: u32 = 4;
/// Steps on the moving tune before the lesson goes on without a spot on.
pub const LIVE_STEPS: u32 = 8;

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
    let (l, r, p) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Primary),
    );

    let touch = ctx.uses_touch();
    let start_prompt = if touch {
        format!(
            "{} starts the dance. Four deep drum beats count you in. {} whenever you are ready.",
            sentence_start(&p),
            sentence_start(&p)
        )
    } else {
        format!(
            "{} starts the dance. Four deep drum beats count you in. Press it whenever you are ready.",
            sentence_start(&p)
        )
    };
    let start = room
        .step(start_prompt, |f: &Floor, _| {
            f.run
                .dance
                .music_started()
                .then(|| "Here comes the tune.".to_string())
        })
        .teaches(&[ParlorAction::Primary]);

    let names = if touch { "gesture" } else { "key" };
    let dance = room.step(
        format!(
            "The caller names each step. {} dances left, {r} dances right, and {p} hops. For now, the music waits for each step and names the {names}. Dance {STEPS} steps.",
            sentence_start(&l)
        ),
        {
            let mut missed = 0;
            move |f: &Floor, ctx: &mut Ctx<Parlor>| {
                let t = f.run.dance.tally();
                if t.hits() >= STEPS || f.run.finished() {
                    return Some(format!("{STEPS} steps danced."));
                }
                if t.missed > missed {
                    missed = t.missed;
                    ctx.say_queued("That was a stumble. Listen for the call, then dance that step.");
                }
                None
            }
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    // One stretch where the tune goes on, as in a real dance, so timing is
    // practised and the spot-on chime is heard.
    // Steps judged before this one began do not count toward it.
    let before = Rc::new(Cell::new(Tally::default()));
    let (live_room, at_start) = (room.clone(), Rc::clone(&before));
    let live_prompt = "Now the music keeps going. Dance each step right on the beat after its call. A small bright chime means spot on. Get one spot on.";
    // The tune waits while this is said, then counts in, so its first
    // call is not lost under the words.
    let page = format!("{STEPS} steps danced. {live_prompt}");
    let again = format!(
        "The tune is over. No spot on yet. {} starts it again.",
        sentence_start(&p)
    );
    let live = room
        .step_mut(live_prompt, {
            let mut seen = 0;
            move |f: &mut Floor, ctx: &mut Ctx<Parlor>| {
                let (t, b) = (f.run.dance.tally(), before.get());
                let live = (t.good + t.close + t.missed) - (b.good + b.close + b.missed);
                if t.spot_on > b.spot_on {
                    return Some("Spot on: 3 points.".to_string());
                }
                // The tune ran out first: it starts again, and the step waits.
                if f.run.finished() {
                    f.tune_again(ctx);
                    before.set(Tally::default());
                    seen = 0;
                    ctx.say_queued(again.clone());
                    return None;
                }
                // Every few steps without a spot on, say how to get one.
                if live >= seen + LIVE_STEPS / 2 {
                    seen = live;
                    ctx.say_queued(
                        "Not spot on yet. Dance each step right on the beat after the call.",
                    );
                }
                None
            }
        })
        .start(move |ctx| {
            live_room.with_mut(|f| {
                f.run.dance.practice = false;
                at_start.set(f.run.dance.tally());
                f.count_in_after(ctx, speech_secs(&page));
            })
        });

    Lesson::new(
        ID,
        "Clover Jig",
        "You are on the floor at the village ceili.",
    )
    .step(start)
    .step(dance)
    .step(live)
}
