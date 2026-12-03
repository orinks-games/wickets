//! The tutorial: on a practice dive, one chest found by sonar and taken,
//! then one wreck salvaged.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction, Rng};

use crate::rules::{wrap, Config, Dive, Expedition, Kind, Layout, BELL_REACH, V2};
use crate::screens::{DiveScreen, Keys, Mode};
use crate::ID;

/// How far off east the sub may point and still face the chest: within
/// this, a straight swim reaches it.
pub const NEAR: f32 = 8.0;
/// Where the chest lies: east of the bell.
pub const CHEST: V2 = V2 { x: 14.0, y: 0.0 };
/// Where the mine lies: south of the chest, beyond ticking range of the
/// way out and the way back.
pub const MINE: V2 = V2 { x: 14.0, y: -18.0 };
/// Where the wreck lies: north of the chest, so the mine is south of a
/// sub that has just salvaged it.
pub const WRECK: V2 = V2 { x: 14.0, y: 16.0 };

/// A practice dive with one chest, east of the bell.
pub fn sea() -> Live<DiveScreen> {
    let config = Config::practice();
    let mut exp = Expedition::new(config.clone(), Rng::seeded(1));
    exp.dive = Dive::with_objects(
        Layout::for_dive(1, &config),
        &config,
        config.hull,
        Vec::new(),
    );
    exp.dive.place(Kind::Chest, CHEST, 60);
    exp.dive.place(Kind::Mine, MINE, 0);
    exp.dive.lesson = true;
    Live::new(DiveScreen::new(exp, Mode::Practice, None))
}

fn dive(s: &DiveScreen) -> Option<&Dive> {
    s.expedition().map(|e| &e.dive)
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, sea())
}

/// The tutorial on `sea`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, sea: Live<DiveScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, u, d, p, s, h) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Primary),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );

    let ping = sea.step(
        format!(
            "{} sends a sonar ping. A treasure chest echoes back with a bright double chime, from where it lies. Ping now.",
            sentence_start(&p)
        ),
        |s: &DiveScreen, _| {
            dive(s)
                .is_some_and(|d| !d.returns.is_empty())
                .then(|| "That bright double chime is the chest, on your right.".to_string())
        },
    )
    .teaches(&[ParlorAction::Primary]);

    let turn = sea.step(
        format!(
            "{} Turn until the chest is straight ahead, and ping to check: its chime comes from in front of you.",
            if ctx.uses_touch() {
                Keys::of(ctx).turn
            } else {
                format!("Hold {l} or {r} to turn the sub.")
            }
        ),
        {
            let mut pings = None;
            move |s: &DiveScreen, ctx: &mut Ctx<Parlor>| {
                let turning = ctx.action_held(ParlorAction::Left)
                    || ctx.action_held(ParlorAction::Right)
                    || s.touch_turning();
                // Ahead means toward the chest from wherever the sub has got to.
                let d = dive(s)?;
                let want = (CHEST - d.pos).heading();
                let off = wrap(want - d.heading + 180.0) - 180.0;
                if !turning && off.abs() <= NEAR {
                    return Some("The chest is ahead of you.".to_string());
                }
                // A ping before the chest is ahead: say which way to turn.
                let before = pings.replace(d.pings).unwrap_or(d.pings);
                if d.pings > before && !turning {
                    ctx.say_queued(if off > 0.0 {
                        "Not ahead yet. The chest is to your right."
                    } else {
                        "Not ahead yet. The chest is to your left."
                    });
                }
                None
            }
        },
    )
    .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    // The wreck arrives with its step, so the first pings answer with the
    // chest alone.
    let site = sea.clone();
    let wreck = sea
        .step(
            "Ping to find a wreck: it echoes back with a hollow metal clang. Swim to it, slow to all stop, and hold still while the grab arm works.",
            |s: &DiveScreen, _| {
                // The dive says what the wreck gave, so the step adds nothing.
                dive(s)?
                    .objects
                    .iter()
                    .any(|o| o.kind == Kind::Wreck && o.loot == 0)
                    .then(String::new)
            },
        )
        .start(move |_| {
            site.with_mut(|s| {
                let Some(exp) = s.expedition_mut() else {
                    return;
                };
                if !exp.dive.objects.iter().any(|o| o.kind == Kind::Wreck) {
                    exp.dive.place(Kind::Wreck, WRECK, 150);
                }
            })
        });

    let mut since = None;
    let mine = sea.step(
        "A mine is south of you. It echoes with a harsh buzzing ring, and ticks faster as you get close. Ping to find it.",
        move |s: &DiveScreen, _| {
            let d = dive(s)?;
            // A mine already bumped into is gone and can never answer.
            if !d.objects.iter().any(|o| o.kind == Kind::Mine && o.active) {
                return Some("You found that mine already, the hard way.".to_string());
            }
            let start = *since.get_or_insert(d.pings);
            // Once every echo of a new ping is back, so the buzz comes first.
            let heard = d.pings > start && !d.echoes_due();
            (heard && d.returns.iter().any(|r| r.kind == Kind::Mine))
                .then(|| "That harsh buzzing ring was the mine. Steer around mines.".to_string())
        },
    )
    // After what the wreck gave, which the dive is saying.
    .after_screen();

    let bell = sea.step(
        format!(
            "Your boat's bell rings two high notes. Head back to the bell. {s} tells you where it is."
        ),
        |s: &DiveScreen, _| {
            dive(s)
                .is_some_and(|d| {
                    // A chest taken close in still counts as a trip out.
                    (d.left_bell || d.carried > 0) && d.bell_distance() < BELL_REACH
                })
                .then(|| "At the bell. Surfacing here banks your treasure.".to_string())
        },
    )
    .teaches(&[ParlorAction::Status]);

    let swim = sea
        .step(
            format!(
            "{} and {d} change your speed, one step at a time. Speed up and swim into the chest.",
            sentence_start(&u)
        ),
            |s: &DiveScreen, _| {
                dive(s)
                    .is_some_and(|d| d.carried > 0)
                    .then(|| "Chest taken.".to_string())
            },
        )
        .teaches(&[ParlorAction::Up, ParlorAction::Down]);

    let nearest = sea.step_press(
        format!(
            "{} points you to the nearest treasure. Press it now.",
            sentence_start(&h)
        ),
        ParlorAction::Hint,
    );

    Lesson::new(
        ID,
        "Sonar Dive",
        "You are at the helm of a small salvage submarine",
    )
    .step(nearest)
    .step(ping)
    .step(turn)
    .step(swim)
    .step(wreck)
    .step(mine)
    .step(bell)
}
