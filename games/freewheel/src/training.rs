//! Training: five short lessons, each a page of explanation and then a
//! test ride on a quiet street.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Pages, Parlor, ParlorAction};

use crate::bike::Bike;
use crate::course::{Course, Hazard, HazardKind, DOOR_EDGE, PARKED_EDGE};
use crate::ride::{hold_prompt, mid, Ride};

/// How many lessons there are.
pub const LESSONS: u32 = 5;
/// Riding this far in the door lesson, with no door crash, passes it.
pub const DOORS_DONE: f64 = 165.0;

/// The quiet street a lesson rides on.
pub fn course(n: u32) -> Course {
    let street = Course::empty("Training street", 400.0);
    match n {
        4 => street
            .with(Hazard {
                kind: HazardKind::Door,
                s: 70.0,
                x0: PARKED_EDGE,
                x1: DOOR_EDGE,
            })
            .with(Hazard {
                kind: HazardKind::Door,
                s: 150.0,
                x0: PARKED_EDGE,
                x1: DOOR_EDGE,
            }),
        5 => street
            .with(Hazard {
                kind: HazardKind::Pothole,
                s: 60.0,
                x0: 2.45,
                x1: 3.15,
            })
            .with(Hazard {
                kind: HazardKind::Pothole,
                s: 120.0,
                x0: 2.45,
                x1: 3.15,
            }),
        _ => street,
    }
}

/// The speed the brake lesson asks for before the stop, metres a second.
pub const BRAKE_FROM: f64 = 5.0;

/// The lesson's page, read before it starts.
pub fn page(ctx: &Ctx<Parlor>, n: u32) -> String {
    let k = |a| ctx.control_name(a);
    let left = k(ParlorAction::Left);
    let right = k(ParlorAction::Right);
    let p = k(ParlorAction::Primary);
    match n {
        1 => format!(
            "Lesson 1 of {LESSONS}: pedal and coast. {} to pedal, and {}. The chain purrs while you pedal, and the freewheel ticks while you coast. The tires and the wind grow with your speed. Pedal up to {}, then coast for 2 seconds.",
            hold_prompt(ctx, ParlorAction::Up),
            ctx.keys_or_touch("let go to coast", "flick down to coast"),
            parlor_core::units::per_hour(20.0)
        ),
        2 => format!(
            "Lesson 2 of {LESSONS}: brake. {} to brake. The brakes squeal as they bite, and they build up over a moment, so start early. Pedal up to {}, then brake to a full stop.",
            hold_prompt(ctx, ParlorAction::Down),
            parlor_core::units::per_hour(BRAKE_FROM * 3.6)
        ),
        3 if ctx.uses_touch() => format!(
            "Lesson 3 of {LESSONS}: steer. {} or {} to slide across the road, with a painted line separating the bike lane from the traffic lane. A short thrum means you crossed the line, and a low rumble means you are pressed against the parked cars or the center line. Get moving, steer out into the traffic lane, then back into the bike lane.",
            hold_prompt(ctx, ParlorAction::Left),
            mid(hold_prompt(ctx, ParlorAction::Right))
        ),
        3 => format!(
            "Lesson 3 of {LESSONS}: steer. {} and {right} slide you across the road while you hold them, with a painted line separating the bike lane from the traffic lane. A short thrum means you crossed the line, and a low rumble means you are pressed against the parked cars or the center line. Get moving, steer out into the traffic lane, then back into the bike lane.",
            sentence_start(&left)
        ),
        4 => format!(
            "Lesson 4 of {LESSONS}: the door zone. Parked car doors can swing open into your path. A faint murmur of parked cars means you are in the door zone. A sharp click from a car is its door handle, and the door creaks open a moment later. {} steers left, so move out of the door zone before they open and make it past both doors.",
            sentence_start(&left)
        ),
        _ => format!(
            "Lesson 5 of {LESSONS}: hop. {} hops while you are moving. Two potholes sit ahead in the bike lane. A pothole ticks from its side, faster and higher as you get closer. Hop over one of them as you reach it. A light double thump is a clean landing, and a deep thud means you went through it.",
            sentence_start(&p)
        ),
    }
}

/// The line said as the lesson's ride starts.
pub fn goal(ctx: &Ctx<Parlor>, n: u32) -> String {
    match n {
        1 => format!("Lesson 1. {} to pedal.", hold_prompt(ctx, ParlorAction::Up)),
        2 => format!(
            "Lesson 2. {} to get up to speed.",
            hold_prompt(ctx, ParlorAction::Up)
        ),
        3 => format!(
            "Lesson 3. Get moving, then {} to steer into the traffic lane.",
            mid(hold_prompt(ctx, ParlorAction::Left))
        ),
        4 => "Lesson 4. Ride on, and move left when a door is about to open.".to_string(),
        _ => format!(
            "Lesson 5. Ride on in the bike lane and {} as you reach a pothole.",
            mid(ctx.control_prompt(ParlorAction::Primary))
        ),
    }
}

/// Training from the first lesson: its page, then its ride. Escape on the
/// page goes back without starting.
pub fn start(ctx: &Ctx<Parlor>, bike: Bike) -> Pages {
    Pages::briefing([page(ctx, 1)]).then(move |ctx| ctx.replace(Ride::training(1, bike)))
}

/// The pages after the last lesson.
pub fn done_pages(_ctx: &Ctx<Parlor>) -> Vec<String> {
    vec![
        "Training complete: you passed all five lessons. You have got pedalling, coasting, braking, steering, the door zone and hopping down.".to_string(),
        "Try a time trial next. Downtown adds cars from behind, curbs, ramps and junction turns, and Hint names how to handle whatever is coming up.".to_string(),
    ]
}
