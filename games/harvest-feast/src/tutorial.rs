//! The tutorial: the first course, one saucepan of cranberry sauce, in the
//! real kitchen.

use hearken::text::sentence_start;
use hearken::Ctx;
use parlor_core::{Lesson, Live, Parlor, ParlorAction};

use crate::kitchen::{Kitchen, Mode, Phase};
use crate::rules::{course, Grade};
use crate::ID;

/// "press Space" or "double tap", mid-sentence.
fn press(ctx: &Ctx<Parlor>, action: ParlorAction) -> String {
    let prompt = ctx.control_prompt(action);
    let mut chars = prompt.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => prompt,
    }
}

/// The kitchen the lesson cooks in: course 1's saucepan. The lesson ends
/// as the dish is done, before the meal is served and scored. The helper
/// never steps in, so sitting idle can't finish the lesson.
pub fn kitchen() -> Live<Kitchen> {
    Live::new(Kitchen::with_course(Mode::Course(1), course(1)).in_lesson())
}

/// Brief beat after a step prompt before the meal's clock resumes; the
/// kitchen's own `RunClock` already holds the clock while speech plays.
fn hold_for(kitchen: &Live<Kitchen>, _line: &str) -> impl FnMut(&mut Ctx<Parlor>) {
    let kitchen = kitchen.clone();
    move |_ctx| kitchen.with_mut(|k| k.hold = 0.5)
}

/// "Perfect." for a step's timing score.
fn grade_of(score: Option<&u32>) -> &'static str {
    Grade::for_score(score.copied().unwrap_or(0)).word()
}

/// The tutorial, naming the player's own controls.
pub fn lesson(ctx: &mut Ctx<Parlor>) -> Lesson {
    lesson_on(ctx, kitchen())
}

/// The tutorial on `kitchen`, which a test can watch.
pub fn lesson_on(ctx: &mut Ctx<Parlor>, kitchen: Live<Kitchen>) -> Lesson {
    let k = |a| ctx.control_name(a);
    let (l, r, p) = (
        k(ParlorAction::Left),
        k(ParlorAction::Right),
        k(ParlorAction::Primary),
    );
    let pp = press(ctx, ParlorAction::Primary);

    let begin = kitchen
        .step(
            format!("{} starts cooking. Start now.", sentence_start(&p)),
            |k: &Kitchen, _| (k.phase == Phase::Cooking).then(String::new),
        )
        .teaches(&[ParlorAction::Primary]);

    let start_text = format!(
        "{} and {r} move between stations. Wait for the recipe to call the cranberries, go to their station, and {pp} to start them.",
        sentence_start(&l)
    );
    let start_hold = hold_for(&kitchen, &start_text);
    let start = kitchen
        .step(start_text, |k: &Kitchen, _| {
            let d = &k.meal.dishes[0];
            d.started()
                .then(|| format!("On the heat. {}", grade_of(d.scores.last())))
        })
        .start(start_hold)
        .teaches(&[ParlorAction::Left, ParlorAction::Right]);

    let tend_text = format!(
        "When the sauce bubbles up, {pp} to stir. Three rising bells mean perfect. Stir it twice, then {pp} once more to take it off the heat."
    );
    let tend_hold = hold_for(&kitchen, &tend_text);
    let tend = kitchen
        .step(tend_text, |k: &Kitchen, _| {
            let d = &k.meal.dishes[0];
            d.done().then(|| {
                format!(
                    "{} Cranberry sauce, done, quality {}.",
                    grade_of(d.scores.last()),
                    d.quality()
                )
            })
        })
        .start(tend_hold);

    Lesson::new(
        ID,
        "Harvest Feast",
        "It is Thanksgiving, and you are running the kitchen",
    )
    .step(begin)
    .step(start)
    .step(tend)
}
