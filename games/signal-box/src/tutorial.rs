//! The tutorial: the five calls by ear, then a few trains in the practice
//! room, where there is no clock.

use hearken::text::{end_sentence, sentence_start};
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction, Step};

use crate::play::{Mode, Signal};
use crate::rules::{window_words, Call, START_WINDOW};
use crate::sound;
use crate::ID;

/// Trains the lesson sends through in the practice room.
const TRAINS: u32 = 5;
/// Trains the lesson sends through on the clock.
pub const TIMED_TRAINS: u32 = 3;

/// The practice room.
pub fn room() -> Live<Signal> {
    let mut signal = Signal::with_seed(Mode::Practice, 9);
    signal.lesson = true;
    Live::new(signal)
}

/// A shift on the clock, for the lesson's last step: a derailment starts
/// it over.
pub fn timed_room() -> Live<Signal> {
    let mut signal = Signal::with_seed(Mode::Shift, 9);
    signal.lesson = true;
    Live::new(signal)
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, room(), timed_room())
}

/// The tutorial on `room` and `timed`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, room: Live<Signal>, timed: Live<Signal>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (p, s, rep) = (
        k(ParlorAction::Primary),
        k(ParlorAction::Status),
        k(ParlorAction::Repeat),
    );
    let (key, press) = if ctx.uses_touch() {
        ("gesture", "Try each gesture")
    } else {
        ("key", "Press each key")
    };
    let keys: Vec<String> = Call::ALL
        .iter()
        .map(|c| format!("{} {}", sentence_start(&k(c.action())), c.deed()))
        .collect();

    let calls = Step::each(
        format!(
            "There are five dispatcher calls, and each one has its own {key}. {}. {press} to try out its call.",
            keys.join(". ")
        ),
        Call::ALL
            .into_iter()
            .map(|c| {
                let reaction: parlor_core::Reaction = Box::new(move |ctx| {
                    sound::play_call(ctx, c);
                    end_sentence(c.word())
                });
                (c.action(), reaction)
            })
            .collect(),
        "Those are all five.",
    );

    let trains = room.step(
        format!(
            "Now you are in the practice room, where there is no clock. {} opens the line. Match each dispatcher call with its {key}. A rush from left to right means your answer was right and the train is through. {} repeats the call whenever you need it. Send {TRAINS} trains through.",
            sentence_start(&p),
            sentence_start(&rep)
        ),
        |sig: &Signal, _| {
            (sig.shift.passed >= TRAINS).then(|| format!("{TRAINS} trains through."))
        },
    )
    .teaches(&[ParlorAction::Primary, ParlorAction::Repeat]);

    let timed = timed.step(
        format!(
            "Now on the clock, like a real shift. A dry, quiet tick keeps the tempo, and it quickens as the time to answer shrinks. Answer each call before its time runs out. A long squeal and a crash means a wrong or late answer derailed the train, and the shift starts over. {} opens the line. Send {TIMED_TRAINS} trains through.",
            sentence_start(&p)
        ),
        |sig: &Signal, _| {
            (sig.shift.passed >= TIMED_TRAINS).then(|| format!("{TIMED_TRAINS} trains through."))
        },
    );

    Lesson::new(
        ID,
        "Signal Box",
        "You are working the night shift in a country junction signal box, throwing levers and ringing back before each train reaches the points",
    )
    .step(calls)
    .step(trains)
    .step(timed)
    .outro(format!(
        "On a real shift, each call has a time window, starting at {} and shrinking as more trains pass. One wrong or late move derails the train and ends the shift. {} reads your shift status and score.",
        window_words(START_WINDOW),
        sentence_start(&s)
    ))
}
