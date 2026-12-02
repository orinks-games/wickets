//! The tutorial: a small practice garden, planted, watered and tended. It is
//! never saved over your own.

use hearken::text::sentence_start;
use hearken::{Ctx, Key};
use parlor_core::{Lesson, Live, Parlor, ParlorAction, Rng};

use crate::rules::{Garden, Plant, Species, Stage};
use crate::screens::RunScreen;
use crate::ID;

/// The planter with the aphids: the squash, row 1, planter 1.
const SQUASH: usize = 0;

/// The practice garden: the starting rooftop, with aphids on the squash.
pub fn plot() -> Live<RunScreen> {
    let mut garden = Garden::home(Rng::seeded(1));
    let mut squash = Plant::at(Species::Squash, Stage::Growing);
    squash.pest = true;
    garden.plots[SQUASH] = Some(squash);
    Live::new(RunScreen::practice(garden))
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, plot())
}

/// The tutorial on `plot`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, plot: Live<RunScreen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (u, d, l, r, s, h) = (
        k(ParlorAction::Up),
        k(ParlorAction::Down),
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Status),
        k(ParlorAction::Hint),
    );

    let act = |a| lower(&ctx.control_prompt(a));
    let (press_w, press_t) = (
        ctx.control_prompt(ParlorAction::Primary),
        act(ParlorAction::Secondary),
    );
    let pick = if ctx.uses_touch() {
        "pick a seed with flick right and flick left, and double tap to plant it".to_string()
    } else {
        format!("pick a seed with {u} and {d}, and press Enter to plant it")
    };

    let walk = plot.step(
        format!(
            "{}, {d}, {l}, and {r} step between planters. A hollow knock means an empty planter. Step onto one.",
            sentence_start(&u)
        ),
        // The game has just said "…: empty soil.", so the step adds nothing.
        |s: &RunScreen, _| s.garden().plant_here().is_none().then(String::new),
    )
    .teaches(&[
        ParlorAction::Up,
        ParlorAction::Down,
        ParlorAction::Left,
        ParlorAction::Right,
    ]);

    // Planting means a new plant, not stepping onto the tomato already here.
    let count = |s: &RunScreen| s.garden().plots.iter().flatten().count();
    let planted = plot.with(count);
    let sow = plot
        .step(
            format!("{press_w} to open your seed packet, {pick}."),
            move |s: &RunScreen, _| {
                (count(s) > planted && s.garden().plant_here().is_some()).then(String::new)
            },
        )
        .teaches(&[ParlorAction::Primary])
        .teaches_keys(&[Key::Return, Key::KpEnter]);

    // Only the seed planted in the lesson counts, not the plants already
    // growing when it began.
    let old: Vec<(usize, f32)> = plot.with(|s| {
        let g = s.garden();
        (0..g.plots.len())
            .filter_map(|i| g.plots[i].as_ref().map(|p| (i, p.water)))
            .collect()
    });
    let water = plot.step(
        format!("{press_w} on a planted planter to water it. Give your new seed a drink."),
        {
            let mut nagged = None;
            move |s: &RunScreen, ctx: &mut Ctx<Parlor>| {
                let g = s.garden();
                let water = g.plant_here().map_or(0.0, |p| p.water);
                let was = old.iter().find(|(i, _)| *i == g.here()).map(|(_, w)| *w);
                match was {
                    None if water >= 1.0 => return Some(String::new()),
                    // An old plant, watered: not the new seed.
                    Some(w) if water > w => {}
                    _ => return None,
                }
                if nagged != Some(g.here()) {
                    nagged = Some(g.here());
                    ctx.say_queued("That plant was already here. Water the seed you just planted.");
                }
                None
            }
        },
    );

    let tend = plot.step(
        format!(
            "Aphids are buzzing on the squash in row 1, planter 1. Step over there and {press_t} to pick them off."
        ),
        |s: &RunScreen, _| {
            s.garden().plots[SQUASH]
                .as_ref()
                .is_some_and(|p| !p.pest)
                .then(String::new)
        },
    )
    .teaches(&[ParlorAction::Secondary]);

    let status = plot.step_press(
        format!(
            "{} checks what needs you. Press it now.",
            sentence_start(&s)
        ),
        ParlorAction::Status,
    );
    let hint = plot.step_press(
        format!(
            "{} points to the nearest job. Press it now.",
            sentence_start(&h)
        ),
        ParlorAction::Hint,
    );

    Lesson::new(
        ID,
        "Rooftop Garden",
        "Turn a city rooftop into a garden whose plants play music together",
    )
    .step(walk)
    .step(sow)
    .step(water)
    .step(tend)
    .step(status)
    .step(hint)
}

/// A sentence-start prompt for the middle of a sentence: "press Tab", "triple tap".
fn lower(prompt: &str) -> String {
    let mut chars = prompt.chars();
    match chars.next() {
        Some(c) => c.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}
