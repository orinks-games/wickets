//! The tutorial: the five training rides in a row, on the player's bike.
//! Each ride's page becomes its step, and the ride itself is the test.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::bike::Bike;
use crate::progress::Choices;
use crate::ride::Ride;
use crate::training::{self, LESSONS};
use crate::ID;

/// Training ride `n`, run inside the tutorial.
pub fn ride(n: u32, bike: Bike) -> Live<Ride> {
    Live::new(Ride::for_lesson(n, bike))
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    let bike = Choices::load(ctx).bike;
    let rides: Vec<Live<Ride>> = (1..=LESSONS).map(|n| ride(n, bike)).collect();
    lesson_on(ctx, rides)
}

/// The tutorial on `rides`, one a lesson, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, rides: Vec<Live<Ride>>) -> Lesson {
    let h = ctx.control_name(ParlorAction::Hint);
    let s = ctx.control_name(ParlorAction::Status);
    let mut lesson = Lesson::new(
        ID,
        "Freewheel",
        "You are a new bike courier hitting the streets of Courier City",
    );
    for (i, live) in rides.iter().enumerate() {
        let n = i as u32 + 1;
        // "Lesson 1 of 5: pedal and coast. ..." without its heading.
        let page = training::page(ctx, n);
        let text = page.split_once(": ").map_or(page.as_str(), |(_, t)| t);
        let keys: &[ParlorAction] = match n {
            1 if ctx.uses_touch() => &[ParlorAction::Up, ParlorAction::Down],
            1 => &[ParlorAction::Up],
            2 => &[ParlorAction::Down],
            3 => &[ParlorAction::Left, ParlorAction::Right],
            _ => &[ParlorAction::Primary],
        };
        let step = live
            .step(sentence_start(text), |r: &Ride, _| {
                r.passed.then(|| "Passed.".to_string())
            })
            .teaches(keys);
        if n == LESSONS {
            let try_now = ctx.keys_or_touch("Press it now.", "Try it now.");
            // The status and hint keys, before the last ride gets going.
            let status = live.step_press(
                format!(
                    "{} gives the nearest danger, your speed and your lane. {try_now}",
                    sentence_start(&s)
                ),
                ParlorAction::Status,
            );
            let hint = live.step_press(
                format!(
                    "{} gives advice on the next hazard. {try_now}",
                    sentence_start(&h)
                ),
                ParlorAction::Hint,
            );
            lesson = lesson.step(status).step(hint);
        }
        lesson = lesson.step(step);
    }
    lesson
}
