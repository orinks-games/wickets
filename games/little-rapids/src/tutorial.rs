//! The tutorial: a petal caught, a ride on the current and a clean catch,
//! in slow practice water where nothing can go wrong.

use std::cell::Cell;
use std::rc::Rc;

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::rules::{Mode, Phase};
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
        if parlor_core::actions::default_touch_lr(ctx) {
            "Swipe left or right and hold to paddle across the stream.".to_string()
        } else {
            let hl = parlor_core::actions::touch_hold_name(ctx, ParlorAction::Left);
            let hr = parlor_core::actions::touch_hold_name(ctx, ParlorAction::Right);
            format!(
                "{} or {hr} to paddle across the stream.",
                sentence_start(&hl)
            )
        }
    } else {
        format!("Hold {l} or {r} to paddle across the stream.")
    };
    // Place the boat off-centre so the player must steer to catch the first
    // petal and enter the current.
    let offset = water.clone();
    let launch = water
        .step(
            format!("{} launches your boat. Launch it now.", sentence_start(&go)),
            |s: &RunScreen, _| (!matches!(s.run.phase, Phase::LeadIn(_))).then(String::new),
        )
        .start(move |_| offset.with_mut(|s| s.run.x = -2.2))
        .teaches(&[ParlorAction::Primary]);
    let mut from = None;
    let steer = water
        .step(
            format!("{paddle} Lapping water means a bank is close on that side. Paddle to one side now."),
            move |s: &RunScreen, _| ((s.run.x - *from.get_or_insert(s.run.x)).abs() >= 1.0).then(String::new),
        )
        .teaches(&[ParlorAction::Left, ParlorAction::Right]);
    let catch = water
        .step(
            "A petal is a soft bell that rises as it floats up to you. Steer until it is straight ahead, and catch it.",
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
        );
    let flow_base = Rc::new(Cell::new(0u32));
    let flow_set = Rc::clone(&flow_base);
    let flow_water = water.clone();
    let current = water
        .step(
            "The current is the fast water, a hiss ahead of you. Steer into it and ride it for a few beats.",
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
            "A catch at the middle of your boat scores double, with a bright ring. Catch one dead center.",
            move |s: &RunScreen, _| (s.run.clean > clean_base.get()).then(|| "Clean.".to_string()),
        )
        .start(move |_| clean_water.with(|s| clean_set.set(s.run.clean)));
    let status = water.step_press(
        format!(
            "{} checks how many you caught. Press it now.",
            sentence_start(&s)
        ),
        ParlorAction::Status,
    );
    let ahead = water.step_press(
        format!("{h} tells you where the current is and what is coming next. Press it now."),
        ParlorAction::Hint,
    );
    let quiet = water.clone();
    Lesson::new(
        ID,
        "Little Rapids",
        "Sail a paper boat down a winding stream",
    )
    .step(launch)
    .step(steer)
    .step(catch)
    .step(current)
    .step(clean)
    .step(status)
    .step(ahead)
    .on_exit(move |ctx| {
        quiet.with_mut(|s| s.silence(ctx));
        // The tutorial taught the petal, so a stream need not stop for it.
        let mut p = crate::progress::Progress::load(ctx);
        p.meet(crate::rules::Kind::Petal);
        p.save(ctx);
    })
}
