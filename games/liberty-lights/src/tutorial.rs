//! The tutorial: one boom, heard and launched back on a real show.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::{Ctx, Key};
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::controls::{finish_prompt, is_finish, Pick};
use crate::rules::{timing_word, Kind, Launch, Phase, Pos};
use crate::show::{Mode, Show};
use crate::ID;

/// When the lesson's boom goes up, in milliseconds after the go.
const BOOM_MS: i32 = 1000;

/// A one-boom show, as level 1 plays it. Enter, and finishing from the
/// wheel, are kept back: the lesson ends before a show is scored.
pub fn sky() -> Live<Show> {
    sky_with(Rc::new(Cell::new(false)))
}

/// The lesson's show, setting `done` when Enter is pressed once every
/// firework has been launched.
pub fn sky_with(done: Rc<Cell<bool>>) -> Live<Show> {
    let show = vec![Launch::new(Kind::Boom, Pos::Center, BOOM_MS)];
    let mut sky = Show::with_show(Mode::Level { level: 1, total: 0 }, show);
    sky.lesson = true;
    Live::new(sky).guard(move |show: &Show, ctx, event| {
        let wheel_finish = ctx.action_for(event) == Some(ParlorAction::Primary)
            && show.round.phase == Phase::Playing
            && show.wheel.current() == Pick::Finish;
        if (is_finish(event) || wheel_finish) && launched_every_kind(show) {
            done.set(true);
            return Some(String::new());
        }
        let finishing = is_finish(event) || wheel_finish;
        finishing.then(|| {
            if show.round.launches.is_empty() {
                let p = ctx.control_name(ParlorAction::Primary);
                if ctx.uses_touch() {
                    format!("Launch the boom first, with {p}.")
                } else {
                    format!("Launch the boom first, with 1 or {p}.")
                }
            } else {
                "Launch each firework first.".to_string()
            }
        })
    })
}

/// Whether the player has launched all four kinds this turn.
fn launched_every_kind(show: &Show) -> bool {
    Kind::ALL
        .iter()
        .all(|k| show.round.launches.iter().any(|l| l.kind == *k))
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let done = Rc::new(Cell::new(false));
    lesson_on(ctx, sky_with(Rc::clone(&done)), done)
}

/// The tutorial on `sky`, which a test can watch. `done` is the flag the
/// sky's guard sets when Enter ends the turn.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, sky: Live<Show>, done: Rc<Cell<bool>>) -> Lesson {
    let p = ctx.control_name(ParlorAction::Primary);
    let t = ctx.control_name(ParlorAction::Secondary);
    let touch = ctx.uses_touch();
    let launch_prompt = if touch {
        format!(
            "{} for your own count-in, then after the go cue {p} again to launch a boom at the same moment. {} replays the show if you want another try.",
            sentence_start(&p),
            sentence_start(&t)
        )
    } else {
        format!(
            "Press {p} for your own count-in, then after the go cue press 1 to launch a boom at the same moment. {} replays the show if you want another try.",
            sentence_start(&t)
        )
    };

    let listen = sky.step(
        format!(
            "{} plays the show, starting with three count-in beats and a go cue that marks time zero. The boom is {}. Pay attention to when it goes up.",
            sentence_start(&p),
            Kind::Boom.describe()
        ),
        |show: &Show, _| {
            (show.round.phase == Phase::YourTurn)
                .then(|| "The show is over, and now it is your turn.".to_string())
        },
    )
    .teaches(&[ParlorAction::Primary]);

    let tab = t.clone();
    let count_in = if touch {
        sentence_start(&p)
    } else {
        format!("Press {p}")
    };
    let launch = sky
        .step_mut(launch_prompt, {
            move |show: &mut Show, ctx: &mut Ctx<Parlor>| {
                let l = *show.round.launches.first()?;
                let word = timing_word(l.ms - BOOM_MS);
                if matches!(word, "poor" | "very poor" | "missed") {
                    // Back to the start of the turn, for a fresh count-in.
                    show.round.launches.clear();
                    show.round.phase = Phase::YourTurn;
                    ctx.say_queued(format!(
                        "{} timing. Launch it at the same moment the boom went up after the go cue. {count_in} for a new count-in, or {tab} replays the show.",
                        sentence_start(word),
                    ));
                    return None;
                }
                Some(format!(
                    "Boom launched, {word} timing. Each firework scores for the right kind, the right spot and accurate timing."
                ))
            }
        })
        // Left and Right aim a launch at its spot.
        .teaches(&[ParlorAction::Secondary, ParlorAction::Left, ParlorAction::Right])
        .teaches_keys(&[Key::Num1, Key::Kp1]);

    // One step for each of the other fireworks.
    let up = ctx.control_name(ParlorAction::Up);
    let down = ctx.control_name(ParlorAction::Down);
    let others: Vec<_> = Kind::ALL[1..]
        .iter()
        .enumerate()
        .map(|(i, &k)| {
            let keys = match k {
                Kind::Crackle => [Key::Num2, Key::Kp2],
                Kind::Whistle => [Key::Num3, Key::Kp3],
                _ => [Key::Num4, Key::Kp4],
            };
            let prompt = if touch {
                if i == 0 {
                    format!(
                        "{} or {down} to choose a {}, then {p} to launch it: {}.",
                        sentence_start(&up),
                        k.name(),
                        k.describe()
                    )
                } else {
                    format!(
                        "Choose a {} and {p} to launch it: {}.",
                        k.name(),
                        k.describe()
                    )
                }
            } else {
                format!("Press {} for a {}: {}.", k.digit(), k.name(), k.describe())
            };
            sky.step(prompt, move |show: &Show, _| {
                show.round
                    .launches
                    .iter()
                    .any(|l| l.kind == k)
                    .then(String::new)
            })
            .teaches(&[ParlorAction::Up, ParlorAction::Down])
            .teaches_keys(&keys)
        })
        .collect();
    let finish = sky
        .step(
            format!("{} when you are done launching.", finish_prompt(ctx)),
            move |_: &Show, _| done.get().then(String::new),
        )
        .teaches_keys(&[Key::Return, Key::KpEnter]);

    let lesson = Lesson::new(
        ID,
        "Liberty Lights",
        "You are the director of the Fourth of July fireworks show",
    )
    .step(listen)
    .step(launch);
    others.into_iter().fold(lesson, Lesson::step).step(finish)
}
