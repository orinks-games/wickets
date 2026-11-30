//! The tutorial: a petal caught, a ride on the current and a clean catch,
//! in slow practice water where nothing can go wrong.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::rules::Mode;
use crate::run::{Launch, RunScreen};
use crate::ID;

/// The practice water.
pub fn water() -> Live<RunScreen> {
    let launch = Launch {
        mode: Mode::Practice,
        seed: Some(7),
    };
    let mut screen = RunScreen::new(launch, None);
    // The boat waits for the start key the lesson teaches.
    screen.run.wait_for_start = true;
    Live::new(screen)
}

pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, water())
}

/// The tutorial on `water`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, water: Live<RunScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, go, s, h) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Primary),
        k(ParlorAction::Status),
        sentence_start(&k(ParlorAction::Hint)),
    );
    let paddle = if ctx.uses_touch() {
        "Swipe left or right and hold to paddle across the stream.".to_string()
    } else {
        format!("Hold {l} or {r} to paddle across the stream.")
    };
    // Place the boat off-centre so the player must steer to catch the first
    // petal and enter the current.
    let offset = water.clone();
    let catch = water
        .step(
            format!(
                "{} launches your boat. {paddle} Lapping water means a bank is close on that side. A petal is a soft bell that rises in pitch as it floats up to you. Steer until it is straight ahead as it reaches you.",
                sentence_start(&go)
            ),
            {
                let mut missed = 0;
                move |s: &RunScreen, ctx: &mut Ctx<Parlor>| {
                    if s.run.caught >= 1 {
                        return Some("Caught.".to_string());
                    }
                    if s.run.offered > missed {
                        missed = s.run.offered;
                        ctx.say_queued("Missed. Steer until the next petal's bell is straight ahead as it reaches you.");
                    }
                    None
                }
            },
        )
        .start(move |_| offset.with_mut(|s| s.run.x = -2.2))
        .teaches(&[ParlorAction::Primary, ParlorAction::Left, ParlorAction::Right]);
    let flow_base = Rc::new(Cell::new(0u32));
    let flow_set = Rc::clone(&flow_base);
    let flow_water = water.clone();
    let current = water
        .step(
            "Ahead of you is the current, the fastest water in the stream. A rising swish means you slipped into it, and its hiss stays ahead of you while you ride it. Steer into it and ride along for a few beats to score points on every beat.",
            move |s: &RunScreen, _| {
                (s.run.flow_beats >= flow_base.get() + 6)
                    .then(|| "Riding the current.".to_string())
            },
        )
        .start(move |_| flow_water.with(|s| flow_set.set(s.run.flow_beats)));
    let clean_base = Rc::new(Cell::new(0u32));
    let clean_set = Rc::clone(&clean_base);
    let clean_water = water.clone();
    let clean = water
        .step(
            "Catching something right at the middle of your boat is a clean catch and scores double. A bright ring on top of the note means clean. Line one up dead center.",
            move |s: &RunScreen, _| (s.run.clean > clean_base.get()).then(|| "Clean.".to_string()),
        )
        .start(move |_| clean_water.with(|s| clean_set.set(s.run.clean)));
    let quiet = water.clone();
    Lesson::new(
        ID,
        "Little Rapids",
        "Sail a paper boat down a winding stream, catching petals and scraps on the beat. Practice here in slow water where nothing can go wrong",
    )
    .step(catch)
    .step(current)
    .step(clean)
    .outro(format!(
        "On a real stream, steer clear of stones, with their low gurgle, and the banks, because a bump resets your combo. A bump is a wooden knock and a splash. {} checks your combo and multiplier, and pressing it again right away gives your score and progress. {h} tells you where the current is and what is coming next.",
        sentence_start(&s)
    ))
    .on_exit(move |ctx| {
        quiet.with_mut(|s| s.silence(ctx));
        // The tutorial taught the petal, so a stream need not stop for it.
        let mut p = crate::progress::Progress::load(ctx);
        p.meet(crate::rules::Kind::Petal);
        p.save(ctx);
    })
}
