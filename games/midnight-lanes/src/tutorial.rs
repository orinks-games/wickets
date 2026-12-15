//! The tutorial: one ball, bowled a step at a time on the real lane.

use std::cell::RefCell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::{Bus, Ctx, Sound};
use parlor_core::{Lesson, Parlor, ParlorAction, Reply, Rng, Step};

use crate::lane::{best_line, POCKET_LEFT};
use crate::play::hint_words;
use crate::rules::{
    aim_words, board_words, pinfall, pins_words, pull, release_words, Line, Rack, CENTRE,
    SWING_END, SWING_TOP,
};
use crate::sound;
use crate::{ID, NAME};

/// The board the lesson stands on, and the board it aims for: the pocket
/// line, which a clean ball always strikes here.
const POCKET_STAND: i32 = POCKET_LEFT.0;
const POCKET_AT: i32 = POCKET_LEFT.0 + POCKET_LEFT.1;

#[derive(Default)]
struct Ball {
    stand: i32,
    aim: i32,
    swing: Option<(f64, Sound)>,
    /// The pins the ball knocked down.
    down: Rack,
}

/// A release further than this from the top of the swing is tried again.
const RETRY_AFTER: f64 = 0.10;

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d, p) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Primary),
    );
    let (s, h) = (k(ParlorAction::Status), k(ParlorAction::Hint));
    let again = ctx.control_prompt(ParlorAction::Primary);
    let now = |a| {
        if ctx.uses_touch() {
            format!("{} now.", ctx.control_prompt(a))
        } else {
            "Press it now.".to_string()
        }
    };
    let ball = Rc::new(RefCell::new(Ball {
        stand: CENTRE,
        ..Ball::default()
    }));

    let b = Rc::clone(&ball);
    let stand = Step::new(
        format!(
            "You are starting on board 20, straight in line with the head pin. Rolling dead center often leaves a split, so angling in from off center gives you a much better shot at a strike. Use {l} and {r} to step left to board {POCKET_STAND}. Each soft shoe step sounds from where you stand."
        ),
        move |ctx, a| {
            let mut ball = b.borrow_mut();
            match a {
                ParlorAction::Left => ball.stand -= 1,
                ParlorAction::Right if ball.stand < CENTRE + 3 => ball.stand += 1,
                _ => return Reply::Nudge,
            }
            sound::play_at(ctx, sound::STEP, ball.stand as f64);
            ctx.rumble(hearken::rumble::Effect::tap());
            let words = board_words(ball.stand);
            if ball.stand == POCKET_STAND {
                Reply::done(words)
            } else {
                Reply::say(words)
            }
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    let b = Rc::clone(&ball);
    let aim = Step::new(
        format!(
            "{} turns your aim one step right, and {d} turns it one step left. A soft high tone sounds from where the ball would cross the pins. Aim right until your line crosses board {POCKET_AT}, the pocket right beside the head pin.",
            sentence_start(&u)
        ),
        move |ctx, a| {
            let mut ball = b.borrow_mut();
            match a {
                ParlorAction::Up => ball.aim += 1,
                ParlorAction::Down => ball.aim -= 1,
                _ => return Reply::Nudge,
            }
            let target = ball.stand + ball.aim;
            sound::play_at(ctx, sound::AIM_TONE, target as f64);
            let line = format!("{}, board {target} at the pins.", sentence_start(&aim_words(ball.aim)));
            if target == POCKET_AT {
                Reply::done(format!("{line} You are aimed into the pocket at an angle."))
            } else {
                Reply::say(line)
            }
        },
    )
    .teaches(&[ParlorAction::Up, ParlorAction::Down]);

    let b = Rc::clone(&ball);
    let b2 = Rc::clone(&ball);
    let swing = Step::new(
        format!(
            "{} starts your swing. A hum rises as the swing climbs to the top, then falls as it comes back down. Tap it, don't hold it. {again} again right as the hum stops rising, to release the ball cleanly. A thump is the ball meeting the lane, and a low rumble rolls toward the pins.",
            sentence_start(&p)
        ),
        move |ctx, a| {
            if a != ParlorAction::Primary {
                return Reply::Nudge;
            }
            let mut ball = b.borrow_mut();
            match ball.swing.take() {
                None => {
                    let s = ctx.audio.start_loop(sound::SWING, None, Bus::EFFECTS);
                    ctx.audio.set_pitch(s, sound::SWING_LOW);
                    ball.swing = Some((0.0, s));
                    Reply::say("Swing.")
                }
                Some((t, s)) => {
                    ctx.audio.stop(s, 40);
                    let error = t - SWING_TOP;
                    if error.abs() > RETRY_AFTER {
                        // Well off the top: the ball stays in hand, and
                        // the swing is tried again.
                        let primary = ctx.control_name(ParlorAction::Primary);
                        let again_p = if ctx.uses_touch() {
                            primary
                        } else {
                            format!("press {primary}")
                        };
                        return Reply::say(format!(
                            "{} Swing again, and {again_p} right as the hum stops rising.",
                            release_words(error)
                        ));
                    }
                    let line = Line::new(ball.stand, ball.aim, pull(error, &mut Rng::seeded(9)));
                    bowl(ctx, &mut ball, line, release_words(error))
                }
            }
        },
    )
    .tick(move |ctx, dt| {
        let mut ball = b2.borrow_mut();
        let (t, s) = ball.swing?;
        let t = t + dt;
        ctx.audio.set_pitch(s, sound::swing_pitch(t, SWING_TOP));
        if t < SWING_END {
            ball.swing = Some((t, s));
            return None;
        }
        ctx.audio.stop(s, 40);
        ball.swing = None;
        let primary = ctx.control_name(ParlorAction::Primary);
        let again_p = if ctx.uses_touch() {
            primary
        } else {
            format!("press {primary}")
        };
        Some(Reply::say(format!(
            "The swing ran out. {} again, then {again_p} once more at the top of the swing.",
            ctx.control_prompt(ParlorAction::Primary)
        )))
    })
    .teaches(&[ParlorAction::Primary]);

    let b = Rc::clone(&ball);
    let status = Step::press(
        format!(
            "{} speaks the frame, the pins standing and your score. {}",
            sentence_start(&s),
            now(ParlorAction::Status)
        ),
        ParlorAction::Status,
        move |_| {
            let down = b.borrow().down.count();
            if down == 10 {
                "Frame 1 done, a strike. Score 10, plus your next two balls.".to_string()
            } else {
                format!(
                    "Frame 1, second ball, {} standing, score {down}.",
                    pins_words(10 - down)
                )
            }
        },
    );

    let b = Rc::clone(&ball);
    let hint = Step::press(
        format!(
            "{} suggests a board and an aim for your next ball. {}",
            sentence_start(&h),
            now(ParlorAction::Hint)
        ),
        ParlorAction::Hint,
        move |_| {
            let ball = b.borrow();
            let left = Rack::FULL.without(ball.down);
            if left.is_empty() {
                let (stand, aim) = best_line(Rack::FULL, ball.stand);
                format!("New rack: board {stand}, {}.", aim_words(aim))
            } else {
                hint_words(left, ball.stand)
            }
        },
    );

    Lesson::new(ID, NAME, "Lane nine is all yours tonight")
        .step(stand)
        .step(aim)
        .step(swing)
        .step(status)
        .step(hint)
}

/// The ball rolls, and the pins fall by the game's own pin model.
fn bowl(ctx: &mut Ctx<Parlor>, ball: &mut Ball, line: Line, release: &str) -> Reply {
    sound::play_at(ctx, sound::RELEASE, ball.stand as f64);
    ctx.rumble(hearken::rumble::Effect::tap());
    if line.gutter() {
        sound::play_at(ctx, sound::GUTTER, line.at);
        ctx.rumble(hearken::rumble::Effect::bump(0.3));
        return Reply::say(format!(
            "{release} A hollow rattle is the gutter: the ball left the lane. {} to swing again.",
            ctx.control_prompt(ParlorAction::Primary)
        ));
    }
    ball.down = pinfall(Rack::FULL, &line);
    let down = ball.down.count();
    sound::play(
        ctx,
        if down >= sound::HEAVY {
            sound::PIN_HEAVY
        } else {
            sound::PIN_LIGHT
        },
    );
    ctx.rumble(if down >= sound::HEAVY {
        hearken::rumble::Effect::thump(0.5)
    } else {
        hearken::rumble::Effect::bump(0.4)
    });
    if down == 10 {
        sound::play(ctx, sound::STRIKE);
        ctx.rumble(hearken::rumble::Effect::celebrate(800));
        Reply::done(format!("{release} Strike, all ten pins."))
    } else {
        Reply::done(format!(
            "{release} {} down.",
            sentence_start(&pins_words(down))
        ))
    }
}
