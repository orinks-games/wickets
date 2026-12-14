//! Interactive tutorials: a game teaches by having the player do things.
//!
//! A [`Lesson`] is a run of [`Step`]s. Each step asks for one thing ("Left
//! steps you one board left. Step to board 15."), waits for the player to
//! do it, answers every press in the game's own sounds and words, and moves
//! on when the thing is done. Help keeps the full guide as pages; the
//! lesson is where a new player learns.
//!
//! Every game gives one through `GameInfo::tutorial`, and its title's
//! Tutorial row opens it. Story mode opens the same lesson for a game the
//! player has never played, with [`needs_lesson`] deciding.
//!
//! A step can be a drill, where the lesson answers each press itself, or
//! live: the game's own play screen runs inside the lesson (see [`Live`])
//! until the player has done what the step asks, such as hit one heart.
//!
//! In a drill the repeat control says the step again, with its sound; in a
//! live step the game keeps its own keys. F1 says which step this is and
//! what it asks; Escape leaves.
//!
//! On a touch screen a drill takes the shared controls' gestures (a
//! double tap is the main action) and a live step takes whatever its
//! screen does. A prompt built with `ctx.control_name` names the gesture
//! by itself; [`Step::gesture`] is a drill for a gesture no shared control
//! has. See `docs/ios.md`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use hearken::text::end_sentence;
use hearken::touch::{Gesture, TouchMode};
use hearken::{Bus, Ctx, InputEvent, Key, State, UiSound};

use crate::pages::PAGE_SOUND;
use crate::{Parlor, ParlorAction, Records};

/// What a step makes of one press.
pub enum Reply {
    /// The step is done. The line is said, then the next step's prompt.
    Done(String),
    /// Heard, and the step goes on. The line is said.
    Say(String),
    /// Not what this step asks for: the step's nudge is said, or its
    /// prompt again.
    Nudge,
}

impl Reply {
    pub fn done(line: impl Into<String>) -> Reply {
        Reply::Done(line.into())
    }
    pub fn say(line: impl Into<String>) -> Reply {
        Reply::Say(line.into())
    }
}

type OnAction = Box<dyn FnMut(&mut Ctx<Parlor>, ParlorAction) -> Reply>;
type OnTick = Box<dyn FnMut(&mut Ctx<Parlor>, f64) -> Option<Reply>>;
type OnStart = Box<dyn FnMut(&mut Ctx<Parlor>)>;
type Done = Box<dyn FnMut(&mut Ctx<Parlor>)>;
type Check = Box<dyn FnMut(&mut Ctx<Parlor>) -> Option<String>>;
type Now = Box<dyn Fn(&Ctx<Parlor>) -> String>;
/// What a control answers with in [`Step::each`].
pub type Reaction = Box<dyn FnMut(&mut Ctx<Parlor>) -> String>;

/// Whether the player is already past a step.
type Skip = Box<dyn FnMut(&mut Ctx<Parlor>) -> bool>;

/// One thing the player learns by doing it.
pub struct Step {
    prompt: String,
    nudge: Option<String>,
    on_start: Option<OnStart>,
    on_action: OnAction,
    on_tick: Option<OnTick>,
    /// Enter (with no action bound to it) finishes the step.
    on_enter: Option<String>,
    /// A gesture of the game's own that finishes the step.
    on_gesture: Option<(Gesture, Reaction)>,
    /// The game screen a live step runs, and what ends the step.
    live: Option<(Rc<dyn LiveScreen>, Check)>,
    /// The step answers the repeat control itself, so F1 says the step.
    own_repeat: bool,
    /// The player is already past it, so the lesson goes straight on.
    skip: Option<Skip>,
    /// The prompt waits behind what the game just said, such as a room's
    /// name and its first row, instead of cutting it off.
    queued: bool,
    /// What to do at this moment, for a step that guides a whole game.
    now: Option<Now>,
    /// Controls this step teaches: from here on they work in the lesson.
    teaches: Vec<ParlorAction>,
    /// Keys with no control that this step teaches, such as Tab.
    teaches_keys: Vec<Key>,
    /// The game named what this step teaches, so the lesson limits keys.
    declares: bool,
    /// A live step done by pressing a control: the flag it sets, and the
    /// control. The game answers the press, and the lesson goes on after it.
    press: Option<(ParlorAction, Rc<Cell<bool>>)>,
}

impl Step {
    /// A step that answers each press with `on_action`. The prompt says
    /// what to do and names the control, built with `ctx.control_name`.
    pub fn new(
        prompt: impl Into<String>,
        on_action: impl FnMut(&mut Ctx<Parlor>, ParlorAction) -> Reply + 'static,
    ) -> Step {
        Step {
            prompt: prompt.into(),
            nudge: None,
            on_start: None,
            on_action: Box::new(on_action),
            on_tick: None,
            on_enter: None,
            on_gesture: None,
            live: None,
            own_repeat: false,
            skip: None,
            queued: false,
            now: None,
            teaches: Vec::new(),
            teaches_keys: Vec::new(),
            declares: false,
            press: None,
        }
    }

    /// Make one gesture that no shared control has, such as a touch and
    /// hold the game reads itself. `react` plays what the game plays for
    /// it and gives the line that ends the step. Name the gesture in the
    /// prompt with `gesture.instruction()` or `gesture.spoken()`. Only for
    /// a lesson a touch screen gets: a keyboard cannot finish the step.
    pub fn gesture(
        prompt: impl Into<String>,
        gesture: Gesture,
        react: impl FnMut(&mut Ctx<Parlor>) -> String + 'static,
    ) -> Step {
        let mut step = Step::new(prompt, |_ctx, _a| Reply::Nudge);
        step.on_gesture = Some((gesture, Box::new(react)));
        step
    }

    /// Press one control. `react` plays what the game plays for it and
    /// gives the line that ends the step.
    pub fn press(
        prompt: impl Into<String>,
        action: ParlorAction,
        mut react: impl FnMut(&mut Ctx<Parlor>) -> String + 'static,
    ) -> Step {
        Step::new(prompt, move |ctx, a| {
            if a == action {
                Reply::Done(react(ctx))
            } else {
                Reply::Nudge
            }
        })
        .taught_by_itself(&[action])
    }

    /// Press each of these controls once, in any order. Each answers with
    /// its own reaction; the step ends with `done` once all are pressed.
    pub fn each(
        prompt: impl Into<String>,
        reactions: Vec<(ParlorAction, Reaction)>,
        done: impl Into<String>,
    ) -> Step {
        let done = done.into();
        let taught: Vec<ParlorAction> = reactions.iter().map(|(a, _)| *a).collect();
        let mut left: Vec<bool> = vec![true; reactions.len()];
        let mut reactions = reactions;
        Step::new(prompt, move |ctx, a| {
            let Some(i) = reactions.iter().position(|(r, _)| *r == a) else {
                return Reply::Nudge;
            };
            let line = (reactions[i].1)(ctx);
            left[i] = false;
            if left.iter().any(|&l| l) {
                Reply::Say(line)
            } else {
                Reply::Done(format!("{} {done}", end_sentence(&line)))
            }
        })
        .taught_by_itself(&taught)
    }

    /// A step that is only words, for a rule there is nothing to press for
    /// yet. Enter, or the main action, goes on. Use few: the player learns
    /// by doing.
    pub fn note(text: impl Into<String>) -> Step {
        let mut step = Step::new(text, |_ctx, a| {
            if a == ParlorAction::Primary {
                Reply::Done(String::new())
            } else {
                Reply::Nudge
            }
        });
        step.on_enter = Some(String::new());
        step
    }

    /// Runs as the step begins, and again when the player asks to hear it
    /// again: play the sound the step is about. In a drill it runs once
    /// the step's line has been spoken, or at the player's first key if
    /// that comes sooner, so the sound is heard after the words about it.
    /// On a live step it runs at once, to set the screen up.
    pub fn start(mut self, f: impl FnMut(&mut Ctx<Parlor>) + 'static) -> Step {
        self.on_start = Some(Box::new(f));
        self
    }

    /// Runs every frame while the step is open, for a step about timing.
    /// Return a reply to speak it, or end the step.
    pub fn tick(mut self, f: impl FnMut(&mut Ctx<Parlor>, f64) -> Option<Reply> + 'static) -> Step {
        self.on_tick = Some(Box::new(f));
        self
    }

    /// What a press that does not fit says, in place of the prompt.
    pub fn nudge(mut self, text: impl Into<String>) -> Step {
        self.nudge = Some(text.into());
        self
    }

    /// The step gives the repeat control its own job, such as reading the
    /// rows rung: help then names F1, not repeat, for hearing the step again.
    pub fn own_repeat(mut self) -> Step {
        self.own_repeat = true;
        self
    }

    /// Leaves the step out when `f` holds as the lesson reaches it: a
    /// player who went off script and is already past it does not hear an
    /// order that no longer fits.
    pub fn skip_when(mut self, f: impl FnMut(&mut Ctx<Parlor>) -> bool + 'static) -> Step {
        self.skip = Some(Box::new(f));
        self
    }

    /// For a live step that guides the player through a whole game, one
    /// move at a time: `now` gives what to do at this moment, and F1 and
    /// the screen's lines say it in place of the prompt.
    pub fn now(mut self, now: impl Fn(&Ctx<Parlor>) -> String + 'static) -> Step {
        self.now = Some(Box::new(now));
        self
    }
    /// The controls this step teaches. Once any step of a lesson names
    /// what it teaches, only the controls taught so far work in it, and
    /// any other key is silent: a key the lesson has not reached does
    /// nothing. Escape and F1 always work. [`Step::press`] and
    /// [`Step::each`] count their own controls as taught.
    pub fn teaches(mut self, actions: &[ParlorAction]) -> Step {
        self.declares = true;
        self.taught_by_itself(actions)
    }

    /// Counts `actions` as taught without turning the key limit on.
    fn taught_by_itself(mut self, actions: &[ParlorAction]) -> Step {
        for a in actions {
            if !self.teaches.contains(a) {
                self.teaches.push(*a);
            }
        }
        self
    }

    /// Keys with no shared control that this step teaches, such as Tab
    /// for a game's own list. See [`Step::teaches`].
    pub fn teaches_keys(mut self, keys: &[Key]) -> Step {
        self.declares = true;
        self.teaches_keys.extend_from_slice(keys);
        self
    }

    /// The step's prompt, as it is spoken.
    /// Says the prompt after what the game is saying as the step begins,
    /// such as a room's name and first row, instead of over it.
    pub fn after_screen(mut self) -> Step {
        self.queued = true;
        self
    }

    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    /// What the step asks for now: its guide's words, or its prompt.
    fn asks(&self, ctx: &Ctx<Parlor>) -> String {
        match &self.now {
            Some(now) => now(ctx),
            None => self.said(ctx),
        }
    }

    /// The prompt as said: a step done by a press asks a touch player to
    /// try the gesture, not to press it.
    fn said(&self, ctx: &Ctx<Parlor>) -> String {
        match self.press {
            Some(_) if ctx.uses_touch() => self.prompt.replace("Press it now.", "Try it now."),
            _ => self.prompt.clone(),
        }
    }

    /// The step's lines on screen: where it is in the lesson, and what it
    /// asks. A guided step is the whole lesson, so it has no number.
    fn heading(&self, at: usize, of: usize, ctx: &Ctx<Parlor>) -> Vec<String> {
        match self.now {
            Some(_) => vec![self.asks(ctx)],
            None => vec![format!("Step {} of {of}", at + 1), self.said(ctx)],
        }
    }
}

/// A game screen run inside a lesson, shared by the live steps made from
/// it, so one practice field can carry several steps. It is entered when
/// its first step begins and left when the lesson moves past it or closes.
/// What the screen says as it is entered is kept quiet, so the step's
/// prompt is heard alone: write the prompt to say where the player is.
pub struct Live<S> {
    cell: Rc<LiveCell<S>>,
}

/// Looks at a key before the live screen does: a line keeps the key from
/// it, and is said instead.
type Guard<S> = Box<dyn Fn(&S, &mut Ctx<Parlor>, &InputEvent) -> Option<String>>;

struct LiveCell<S> {
    screen: RefCell<S>,
    entered: Cell<bool>,
    guard: RefCell<Option<Guard<S>>>,
}

trait LiveScreen {
    fn begin(&self, ctx: &mut Ctx<Parlor>);
    fn input(&self, ctx: &mut Ctx<Parlor>, event: &InputEvent);
    fn update(&self, ctx: &mut Ctx<Parlor>, dt: f64);
    fn resume(&self, ctx: &mut Ctx<Parlor>);
    fn resume_quiet(&self, ctx: &mut Ctx<Parlor>);
    fn end(&self, ctx: &mut Ctx<Parlor>);
    fn lines(&self, ctx: &Ctx<Parlor>) -> Vec<String>;
    fn visuals(&self, ctx: &Ctx<Parlor>) -> hearken::visuals::Scene;
    fn touch_mode(&self) -> TouchMode;
    fn pad_keys(&self) -> &'static [hearken::PadKey];
}

impl<S: State<Parlor>> LiveScreen for LiveCell<S> {
    fn pad_keys(&self) -> &'static [hearken::PadKey] {
        self.screen.borrow().pad_keys()
    }
    fn begin(&self, ctx: &mut Ctx<Parlor>) {
        if !self.entered.replace(true) {
            // The step's prompt sets the scene, so the screen's own opening
            // (where you are, the controls) is not said over it. Its sounds
            // still start.
            unspoken(ctx, |ctx| self.screen.borrow_mut().enter(ctx));
        }
    }
    fn input(&self, ctx: &mut Ctx<Parlor>, event: &InputEvent) {
        if let Some(guard) = self.guard.borrow().as_ref() {
            if let Some(line) = guard(&self.screen.borrow(), ctx, event) {
                ctx.say(line);
                return;
            }
        }
        self.screen.borrow_mut().handle_input(ctx, event);
    }
    fn update(&self, ctx: &mut Ctx<Parlor>, dt: f64) {
        self.screen.borrow_mut().update(ctx, dt);
    }
    fn resume(&self, ctx: &mut Ctx<Parlor>) {
        self.screen.borrow_mut().resume(ctx);
    }
    fn resume_quiet(&self, ctx: &mut Ctx<Parlor>) {
        self.screen.borrow_mut().resume_quiet(ctx);
    }
    fn end(&self, ctx: &mut Ctx<Parlor>) {
        if self.entered.replace(false) {
            self.screen.borrow_mut().exit(ctx);
        }
    }
    fn lines(&self, ctx: &Ctx<Parlor>) -> Vec<String> {
        self.screen.borrow().lines(ctx)
    }
    fn visuals(&self, ctx: &Ctx<Parlor>) -> hearken::visuals::Scene {
        self.screen.borrow().visuals(ctx)
    }
    fn touch_mode(&self) -> TouchMode {
        self.screen.borrow().touch_mode()
    }
}

/// Runs `f` with nothing it says reaching the voice, the transcript or the
/// log.
fn unspoken(ctx: &mut Ctx<Parlor>, f: impl FnOnce(&mut Ctx<Parlor>)) {
    let speech = std::mem::replace(&mut ctx.speech, Box::new(hearken::speech::NullSpeech));
    let said = ctx.said;
    let level = log::max_level();
    log::set_max_level(log::LevelFilter::Off);
    f(ctx);
    log::set_max_level(level);
    // Drop the lines by count, not back to the old length: a transcript at
    // Hearken's cap drops its oldest line for each new one, so its length
    // never changes and the unspoken lines would stay.
    let added = usize::try_from(ctx.said - said).unwrap_or(usize::MAX);
    let keep = ctx.transcript.len().saturating_sub(added);
    ctx.transcript.truncate(keep);
    ctx.said = said;
    ctx.speech = speech;
}

impl<S> Clone for Live<S> {
    fn clone(&self) -> Self {
        Live {
            cell: Rc::clone(&self.cell),
        }
    }
}

impl<S: State<Parlor> + 'static> Live<S> {
    /// The screen to run, such as the game's practice field.
    pub fn new(screen: S) -> Live<S> {
        Live {
            cell: Rc::new(LiveCell {
                screen: RefCell::new(screen),
                entered: Cell::new(false),
                guard: RefCell::new(None),
            }),
        }
    }

    /// Keeps keys from the screen that would leave the lesson's ground,
    /// such as one that finishes and scores a run: `guard` sees each key
    /// first, and a line it gives is said instead.
    pub fn guard(
        self,
        guard: impl Fn(&S, &mut Ctx<Parlor>, &InputEvent) -> Option<String> + 'static,
    ) -> Live<S> {
        *self.cell.guard.borrow_mut() = Some(Box::new(guard));
        self
    }

    /// A look at the screen, for a test that plays the lesson.
    pub fn with<R>(&self, f: impl FnOnce(&S) -> R) -> R {
        f(&self.cell.screen.borrow())
    }

    /// A change to the screen from a step's `start`, such as holding a
    /// sound back until the step's prompt has been said, or sending a
    /// ghost as the step begins.
    pub fn with_mut<R>(&self, f: impl FnOnce(&mut S) -> R) -> R {
        f(&mut self.cell.screen.borrow_mut())
    }

    /// A step on this screen. The screen gets every key but Escape, and
    /// after each key and frame `check` looks at it: a line ends the step.
    pub fn step(
        &self,
        prompt: impl Into<String>,
        mut check: impl FnMut(&S, &mut Ctx<Parlor>) -> Option<String> + 'static,
    ) -> Step {
        let cell = Rc::clone(&self.cell);
        let mut step = Step::new(prompt, |_ctx, _a| Reply::Nudge);
        let screen: Rc<dyn LiveScreen> = Rc::clone(&self.cell) as Rc<dyn LiveScreen>;
        step.live = Some((
            screen,
            Box::new(move |ctx| check(&cell.screen.borrow(), ctx)),
        ));
        step
    }

    /// A step done once the player presses `action`: the game answers the
    /// press as it always does, such as a status read, and the lesson goes
    /// on after the game's words. The step teaches `action`.
    pub fn step_press(&self, prompt: impl Into<String>, action: ParlorAction) -> Step {
        let pressed = Rc::new(Cell::new(false));
        let seen = Rc::clone(&pressed);
        let mut step = self.step(prompt, move |_, _| seen.get().then(String::new));
        step.press = Some((action, pressed));
        step.teaches(&[action])
    }

    /// A step whose check may change the screen, such as starting the
    /// round again after the player got it wrong, so the step repeats
    /// until it is done right. Otherwise as [`Live::step`].
    pub fn step_mut(
        &self,
        prompt: impl Into<String>,
        mut check: impl FnMut(&mut S, &mut Ctx<Parlor>) -> Option<String> + 'static,
    ) -> Step {
        let cell = Rc::clone(&self.cell);
        let mut step = Step::new(prompt, |_ctx, _a| Reply::Nudge);
        let screen: Rc<dyn LiveScreen> = Rc::clone(&self.cell) as Rc<dyn LiveScreen>;
        step.live = Some((
            screen,
            Box::new(move |ctx| check(&mut cell.screen.borrow_mut(), ctx)),
        ));
        step
    }
}

/// The longest a drill's own sound waits for its step's line, in seconds:
/// as long as Hearken's own speech hold lasts (`hearken::SpeechHold`).
pub const START_WAIT_S: f64 = 20.0;

/// What [`Lesson::every_frame`] runs: the step the player is on, and the
/// frame's time.
type OnFrame = Box<dyn FnMut(&mut Ctx<Parlor>, usize, f64)>;

/// How long a drill's own sound waits to learn whether the voice says when
/// it stops speaking (`Ctx::speech_reports`), in seconds. A voice that can
/// answers within a tenth of a second. One that can't (JAWS, NVDA before
/// 2026.3) would leave the wait to Hearken's estimate of the line, which
/// is too long at a fast speech rate, so the sound plays then instead.
pub const REPORT_WAIT_S: f64 = 0.3;

/// A game's interactive tutorial. See the module docs.
pub struct Lesson {
    id: &'static str,
    frame: Option<OnFrame>,
    name: String,
    lead: Option<String>,
    intro: String,
    steps: Vec<Step>,
    outro: String,
    at: usize,
    begun: bool,
    /// The opening line is still playing: the live game waits for it, so
    /// nothing the game says cuts it off. A key ends the wait.
    opening: bool,
    /// A drill's own sound ([`Step::start`]) has yet to play: it waits for
    /// the step's line, so the player hears what to do and then the sound,
    /// not the sound under the words. A key ends the wait.
    start_due: bool,
    /// How long the sound has waited, so a voice that never reports it is
    /// done cannot hold the step for good.
    waited_s: f64,
    done: Option<Done>,
    cleanup: Option<Done>,
    /// Every step is done and the closing line said: Enter goes on.
    closed: Option<String>,
}

impl Lesson {
    /// A lesson for game `id`, called `name` ("Midnight Lanes"). The intro
    /// is one or two sentences on what the game is, said before the first
    /// step.
    pub fn new(id: &'static str, name: &str, intro: impl Into<String>) -> Lesson {
        Lesson {
            id,
            frame: None,
            name: name.to_string(),
            lead: None,
            intro: intro.into(),
            steps: Vec::new(),
            outro: String::new(),
            at: 0,
            begun: false,
            opening: false,
            start_due: false,
            waited_s: 0.0,
            done: None,
            cleanup: None,
            closed: None,
        }
    }

    pub fn step(mut self, step: Step) -> Lesson {
        self.steps.push(step);
        self
    }

    /// Runs every frame the lesson is open, from its opening line to its
    /// last, with the step the player is on ([`Lesson::len`] once every
    /// step is done) and the frame's time: for what lasts longer than a
    /// step, such as the lesson's own music. [`Lesson::on_exit`] stops it.
    pub fn every_frame(mut self, f: impl FnMut(&mut Ctx<Parlor>, usize, f64) + 'static) -> Lesson {
        self.frame = Some(Box::new(f));
        self
    }

    /// A line said before the intro, in the same breath: story mode's
    /// errand line when an errand opens the lesson.
    pub fn lead(mut self, line: impl Into<String>) -> Lesson {
        self.lead = Some(line.into());
        self
    }

    /// Said once the last step is done: where to go next, such as the
    /// practice row.
    pub fn outro(mut self, text: impl Into<String>) -> Lesson {
        self.outro = text.into();
        self
    }

    /// What to do once the lesson is finished, in place of going back to
    /// the screen beneath with the closing line. The closing line is said
    /// first. Story mode uses this to carry on with its programme.
    pub fn then(mut self, done: impl FnMut(&mut Ctx<Parlor>) + 'static) -> Lesson {
        self.done = Some(Box::new(done));
        self
    }

    /// Runs when the lesson closes, finished or not: stop the loops its
    /// steps started.
    pub fn on_exit(mut self, f: impl FnMut(&mut Ctx<Parlor>) + 'static) -> Lesson {
        self.cleanup = Some(Box::new(f));
        self
    }

    /// How many steps the lesson has.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The game this lesson teaches.
    pub fn id(&self) -> &'static str {
        self.id
    }

    /// Every step's prompt, in order, for tests and the text check.
    pub fn prompts(&self) -> Vec<&str> {
        self.steps.iter().map(Step::prompt).collect()
    }

    /// Begins the step the lesson is on, as its line is said. A live
    /// step's screen is set up and entered now. A drill's own sound waits
    /// for the line (see [`Lesson::play_start`]).
    fn start_step(&mut self, ctx: &mut Ctx<Parlor>) {
        let Some(step) = self.steps.get_mut(self.at) else {
            return;
        };
        let due = match &step.live {
            Some((live, _)) => {
                if let Some(start) = step.on_start.as_mut() {
                    start(ctx);
                }
                live.begin(ctx);
                false
            }
            None => step.on_start.is_some(),
        };
        self.start_due = due;
        self.waited_s = 0.0;
    }

    /// Plays a drill's own sound, once: its line has played out, or the
    /// player pressed on.
    fn play_start(&mut self, ctx: &mut Ctx<Parlor>) {
        if !std::mem::take(&mut self.start_due) {
            return;
        }
        let start = self
            .steps
            .get_mut(self.at)
            .and_then(|s| s.on_start.as_mut());
        if let Some(start) = start {
            start(ctx);
        }
    }

    /// Runs the live step's check, and ends the step on a line.
    fn check_live(&mut self, ctx: &mut Ctx<Parlor>) {
        let Some(step) = self.steps.get_mut(self.at) else {
            return;
        };
        let Some((_, check)) = step.live.as_mut() else {
            return;
        };
        if let Some(line) = check(ctx) {
            self.advance(ctx, line);
        }
    }

    fn end_live(&mut self, ctx: &mut Ctx<Parlor>) {
        for step in &self.steps {
            if let Some((live, _)) = &step.live {
                live.end(ctx);
            }
        }
    }

    fn reply(&mut self, ctx: &mut Ctx<Parlor>, reply: Reply) {
        match reply {
            Reply::Say(line) => ctx.say(line),
            Reply::Nudge => {
                let step = &self.steps[self.at];
                let line = step.nudge.clone().unwrap_or_else(|| step.said(ctx));
                ctx.say(line);
            }
            Reply::Done(line) => self.advance(ctx, line),
        }
    }

    fn advance(&mut self, ctx: &mut Ctx<Parlor>, line: String) {
        let was = self.steps[self.at].live.as_ref().map(|(l, _)| Rc::clone(l));
        // A step done by a press lets the game finish answering it.
        // So does the opening line, which nothing cuts off.
        let after_press = self.steps[self.at].press.is_some() || self.opening;
        self.at += 1;
        while let Some(skip) = self.steps.get_mut(self.at).and_then(|s| s.skip.as_mut()) {
            if !skip(ctx) {
                break;
            }
            self.at += 1;
        }
        let next = self
            .steps
            .get(self.at)
            .and_then(|s| s.live.as_ref())
            .map(|(l, _)| Rc::clone(l));
        if let Some(was) = was {
            if !next.is_some_and(|n| Rc::ptr_eq(&n, &was)) {
                was.end(ctx);
            }
        }
        let said = if line.trim().is_empty() {
            String::new()
        } else {
            format!("{} ", end_sentence(&line))
        };
        if self.at < self.steps.len() {
            ctx.audio.play(PAGE_SOUND, Bus::UI);
            let line = format!("{said}{}", self.steps[self.at].said(ctx));
            if self.steps[self.at].queued || after_press {
                ctx.say_queued(line);
            } else {
                ctx.say(line);
            }
            self.start_step(ctx);
        } else {
            self.finish(ctx, said, after_press);
        }
    }

    /// The last step is done: the closing line is said, and the lesson
    /// stays open until the player presses Enter, so it never ends on them
    /// mid-line.
    fn finish(&mut self, ctx: &mut Ctx<Parlor>, said: String, queued: bool) {
        mark_tutorial_done(ctx, self.id);
        self.start_due = false;
        ctx.play_ui(UiSound::Notify);
        let go_on = ctx.keys_or_touch("Enter to continue.", "Double tap to continue.");
        let outro = if self.outro.trim().is_empty() {
            String::new()
        } else {
            format!("{} ", end_sentence(&self.outro))
        };
        let closing = format!("Tutorial done. {outro}{go_on}");
        if queued {
            ctx.say_queued(format!("{said}{closing}"));
        } else {
            ctx.say(format!("{said}{closing}"));
        }
        // Repeat says the closing line again, without the last step's words.
        self.closed = Some(closing);
    }

    /// Enter after the closing line: back to the title, or on with story
    /// mode's programme.
    fn leave_closed(&mut self, ctx: &mut Ctx<Parlor>) {
        self.closed = None;
        ctx.play_ui(UiSound::Select);
        match self.done.take() {
            Some(mut done) => done(ctx),
            None => ctx.pop(),
        }
    }

    /// Whether the lesson names what its steps teach, so untaught keys
    /// stay silent.
    fn limits_keys(&self) -> bool {
        self.steps.iter().any(|s| s.declares)
    }

    /// Whether this press is for a control or key taught so far. Releases,
    /// sticks and the game's own gestures always go through.
    fn taught(&self, ctx: &Ctx<Parlor>, event: &InputEvent) -> bool {
        if !self.limits_keys() {
            return true;
        }
        // Only what the lesson has taught so far: a key a later step
        // teaches stays silent until then, so the player goes step by step.
        let upto = &self.steps[..=self.at.min(self.steps.len() - 1)];
        if let Some(action) = ctx.action_for(event) {
            return upto.iter().any(|s| s.teaches.contains(&action));
        }
        // A list's own jumps go with the arrows that move through it.
        let arrows = upto.iter().any(|s| {
            s.teaches
                .iter()
                .any(|a| matches!(a, ParlorAction::Up | ParlorAction::Down))
        });
        match event.pressed() {
            Some(key) => {
                matches!(key, Key::Escape | Key::F1)
                    || arrows && matches!(key, Key::Home | Key::End | Key::PageUp | Key::PageDown)
                    || upto.iter().any(|s| s.teaches_keys.contains(&key))
            }
            None => !matches!(event, InputEvent::ControllerButtonDown { .. }),
        }
    }
}

impl State<Parlor> for Lesson {
    fn visuals(&self, ctx: &Ctx<Parlor>) -> hearken::visuals::Scene {
        let mut scene = self
            .steps
            .get(self.at)
            .and_then(|step| step.live.as_ref())
            .map(|(live, _)| live.visuals(ctx))
            .unwrap_or_default();
        if let Some(step) = self.steps.get(self.at) {
            let mut lines = step.heading(self.at, self.steps.len(), ctx);
            lines.append(&mut scene.lines);
            scene.lines = lines;
        }
        scene
    }

    fn name(&self) -> &'static str {
        "lesson"
    }

    /// A live step's controller keys are its screen's, so a step that asks
    /// for a game key can be done on the pad.
    fn pad_keys(&self) -> &'static [hearken::PadKey] {
        match self.steps.get(self.at).and_then(|s| s.live.as_ref()) {
            Some((live, _)) => live.pad_keys(),
            None => &[],
        }
    }

    /// A drill reads the shared controls' gestures; a live step reads
    /// what its screen reads.
    fn touch_mode(&self) -> TouchMode {
        match self.steps.get(self.at).and_then(|s| s.live.as_ref()) {
            Some((live, _)) => live.touch_mode(),
            None => TouchMode::Play,
        }
    }

    fn enter(&mut self, ctx: &mut Ctx<Parlor>) {
        if self.begun {
            return self.resume(ctx);
        }
        self.begun = true;
        crate::songs::lesson_opened(ctx);
        // The title's music stops as the lesson opens, as it does for a
        // run: a game that plays music of its own starts it with the step.
        // The title starts its music again when the lesson closes.
        ctx.audio.play_music(None, false);
        ctx.audio.play(PAGE_SOUND, Bus::UI);
        let intro = match &self.lead {
            Some(lead) => format!("{} {}", end_sentence(lead), end_sentence(&self.intro)),
            None => end_sentence(&self.intro),
        };
        match self.steps.first() {
            Some(step) => {
                let opening = format!("{intro} {}", step.said(ctx));
                // The game starts first, so a line it says as it starts
                // is cut off by the opening, never the other way round.
                self.start_step(ctx);
                ctx.say(opening);
                self.opening = true;
            }
            None => {
                ctx.say(intro);
                self.finish(ctx, String::new(), false);
            }
        }
    }

    fn exit(&mut self, ctx: &mut Ctx<Parlor>) {
        self.end_live(ctx);
        if self.begun {
            crate::songs::lesson_closed(ctx);
        }
        if let Some(cleanup) = self.cleanup.as_mut() {
            cleanup(ctx);
        }
    }

    /// Back from a screen on top. A live game says where the player is, as
    /// it would after its own menus and pages; a drill says its step.
    fn resume(&mut self, ctx: &mut Ctx<Parlor>) {
        let Some(step) = self.steps.get(self.at) else {
            return;
        };
        match &step.live {
            Some((live, _)) => {
                let live = Rc::clone(live);
                live.resume(ctx);
                self.check_live(ctx);
            }
            None => {
                ctx.say(step.said(ctx));
                self.start_step(ctx);
            }
        }
    }

    /// Back from a screen the live game opened, such as a seed packet: the
    /// game carries on, and the step is not said over it.
    fn resume_quiet(&mut self, ctx: &mut Ctx<Parlor>) {
        if let Some((live, _)) = self.steps.get(self.at).and_then(|s| s.live.as_ref()) {
            let live = Rc::clone(live);
            live.resume_quiet(ctx);
            self.check_live(ctx);
        }
    }

    fn handle_input(&mut self, ctx: &mut Ctx<Parlor>, event: &InputEvent) {
        if !event.is_repeat() && (event.pressed().is_some() || event.as_gesture().is_some()) {
            self.opening = false;
        }
        if let Some(closing) = self.closed.clone() {
            if event.is_repeat() {
                return;
            }
            let primary = ctx.uses_touch() && ctx.action_for(event) == Some(ParlorAction::Primary);
            match event.pressed() {
                Some(Key::Return | Key::KpEnter | Key::Escape) => self.leave_closed(ctx),
                _ if primary => self.leave_closed(ctx),
                _ if ctx.action_for(event) == Some(ParlorAction::Repeat) => ctx.say(closing),
                _ => {}
            }
            return;
        }
        if self.at >= self.steps.len() {
            return;
        }
        let drill_repeat = self.steps[self.at].live.is_none()
            && ctx.action_for(event) == Some(ParlorAction::Repeat);
        if !drill_repeat
            && event.pressed() != Some(Key::Escape)
            && !(self.steps[self.at].live.is_none()
                && matches!(event.pressed(), Some(Key::Return | Key::KpEnter)))
            && !self.taught(ctx, event)
        {
            return;
        }
        if let Some((live, _)) = &self.steps[self.at].live {
            if event.pressed() == Some(Key::Escape) {
                ctx.play_ui(UiSound::Back);
                ctx.pop_with("Tutorial left.");
                return;
            }
            let live = Rc::clone(live);
            live.input(ctx, event);
            if let Some((action, pressed)) = &self.steps[self.at].press {
                let down = matches!(
                    event,
                    InputEvent::KeyDown { .. }
                        | InputEvent::ControllerButtonDown { .. }
                        | InputEvent::Gesture { .. }
                ) && !event.is_repeat();
                if down && ctx.action_for(event) == Some(*action) {
                    pressed.set(true);
                }
            }
            self.check_live(ctx);
            return;
        }
        if event.is_repeat() {
            return;
        }
        if event.pressed().is_some() || event.as_gesture().is_some() {
            // The player pressed on before the line was over: the step's
            // sound plays now. Not for a key that leaves, nor for one that
            // says the step again, whose sound still comes after the line.
            if event.pressed() == Some(Key::Escape) {
                self.start_due = false;
            } else if !drill_repeat {
                self.play_start(ctx);
            }
        }
        if let Some(made) = event.as_gesture() {
            if let Some((gesture, react)) = self.steps[self.at].on_gesture.as_mut() {
                let reply = if *gesture == made {
                    Reply::Done(react(ctx))
                } else {
                    Reply::Nudge
                };
                self.reply(ctx, reply);
                return;
            }
        }
        if let Some(action) = ctx.action_for(event) {
            let reply = (self.steps[self.at].on_action)(ctx, action);
            if matches!(reply, Reply::Nudge) && action == ParlorAction::Repeat {
                ctx.say(self.steps[self.at].said(ctx));
                self.start_step(ctx);
                return;
            }
            self.reply(ctx, reply);
            return;
        }
        match event.pressed() {
            Some(Key::Escape) => {
                ctx.play_ui(UiSound::Back);
                ctx.pop_with("Tutorial left.");
            }
            Some(Key::Return | Key::KpEnter) => match self.steps[self.at].on_enter.clone() {
                Some(line) => self.advance(ctx, line),
                None => self.reply(ctx, Reply::Nudge),
            },
            Some(_) => self.reply(ctx, Reply::Nudge),
            // A gesture no control has says the step again, as a key does.
            None if event.as_gesture().is_some() => self.reply(ctx, Reply::Nudge),
            None => {}
        }
    }

    fn update(&mut self, ctx: &mut Ctx<Parlor>, dt: f64) {
        if let Some(frame) = self.frame.as_mut() {
            frame(ctx, self.at, dt);
        }
        if self.start_due {
            // A drill's sound comes once its line has played out, and its
            // timing starts with the sound. Only a voice that says when it
            // stops is waited for: with one that can't, the sound plays
            // under the line, as it did before.
            self.waited_s += dt;
            let follows_voice = self.waited_s < REPORT_WAIT_S || ctx.speech_reports();
            if ctx.speech_busy() && follows_voice && self.waited_s < START_WAIT_S {
                return;
            }
            self.play_start(ctx);
        }
        if self.opening {
            if ctx.speech_busy() {
                // The game's clock stands still, but it still sees the
                // frame, and a step already done ends.
                if let Some((live, _)) = self.steps.get(self.at).and_then(|s| s.live.as_ref()) {
                    Rc::clone(live).update(ctx, 0.0);
                    self.check_live(ctx);
                }
                return;
            }
            self.opening = false;
        }
        let Some(step) = self.steps.get_mut(self.at) else {
            return;
        };
        if let Some((live, _)) = &step.live {
            let live = Rc::clone(live);
            live.update(ctx, dt);
            let at = self.at;
            self.check_live(ctx);
            // A live step's tick runs too, while the step stands: it can
            // put the practice field right when the player goes off the
            // script.
            if self.at == at {
                if let Some(tick) = self.steps[at].on_tick.as_mut() {
                    if let Some(reply) = tick(ctx, dt) {
                        self.reply(ctx, reply);
                    }
                }
            }
            return;
        }
        let Some(tick) = step.on_tick.as_mut() else {
            return;
        };
        if let Some(reply) = tick(ctx, dt) {
            self.reply(ctx, reply);
        }
    }

    fn lines(&self, ctx: &Ctx<Parlor>) -> Vec<String> {
        match self.steps.get(self.at) {
            Some(step) => {
                let mut lines = step.heading(self.at, self.steps.len(), ctx);
                if let Some((live, _)) = &step.live {
                    lines.extend(live.lines(ctx));
                }
                lines
            }
            None => Vec::new(),
        }
    }

    fn help(&self, ctx: &Ctx<Parlor>) -> String {
        if self.closed.is_some() {
            let go_on = ctx.keys_or_touch("Enter goes back.", "Double tap goes back.");
            return format!("{} tutorial, done. {go_on}", self.name);
        }
        let step = self.steps.get(self.at);
        let prompt = step.map(|s| s.asks(ctx)).unwrap_or_default();
        if step.is_some_and(|s| s.now.is_some()) {
            return format!(
                "{} tutorial. {prompt} F1 repeats this. Escape leaves the tutorial.",
                self.name
            );
        }
        let again = if step.is_some_and(|s| s.live.is_some() || s.own_repeat) {
            "F1 says this step again.".to_string()
        } else {
            format!(
                "{} says this step again.",
                hearken::text::sentence_start(&ctx.control_name(ParlorAction::Repeat))
            )
        };
        format!(
            "{} tutorial, step {} of {}. {prompt} {again} Escape leaves the tutorial.",
            self.name,
            (self.at + 1).min(self.steps.len()),
            self.steps.len(),
        )
    }
}

fn tutorial_key(id: &str) -> String {
    // The key from when the tutorial was pages: a player who read those
    // counts as taught.
    format!("{id}/tutorial_read")
}

fn played_key(id: &str) -> String {
    format!("{id}/played")
}

/// How well the player knows a game, read from its saved keys. The title
/// and story mode decide from this: `New` says "New here?", starts the
/// cursor on Tutorial and plans a lesson; anything else plays. Finishing
/// the tutorial ([`mark_tutorial_done`]) and finishing a run
/// ([`mark_played`]) each move it one way; nothing moves it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Familiarity {
    /// Never taught, never played.
    New,
    /// Finished the tutorial, no run yet.
    Taught,
    /// Finished a run, scored or played a challenge, tutorial not finished.
    Played,
    /// Both taught and played.
    Settled,
}

impl Familiarity {
    /// Whether the player has finished the tutorial.
    pub fn taught(self) -> bool {
        matches!(self, Familiarity::Taught | Familiarity::Settled)
    }

    /// Whether the player has played the game.
    pub fn played(self) -> bool {
        matches!(self, Familiarity::Played | Familiarity::Settled)
    }
}

/// The player's familiarity with game `id`.
pub fn familiarity(ctx: &mut Ctx<Parlor>, id: &str) -> Familiarity {
    let taught: bool = Records::load(ctx, &tutorial_key(id));
    let played = Records::load::<bool>(ctx, &played_key(id)) || {
        // Saves from before the flag: any score or challenge result counts.
        let scores: std::collections::BTreeMap<String, u64> =
            Records::load(ctx, &format!("{id}/scores"));
        let challenges: std::collections::BTreeMap<String, u64> =
            Records::load(ctx, &format!("{id}/challenges"));
        !scores.is_empty() || !challenges.is_empty()
    };
    match (taught, played) {
        (false, false) => Familiarity::New,
        (true, false) => Familiarity::Taught,
        (false, true) => Familiarity::Played,
        (true, true) => Familiarity::Settled,
    }
}

/// Whether the player has finished this game's tutorial.
pub fn tutorial_done(ctx: &mut Ctx<Parlor>, id: &str) -> bool {
    familiarity(ctx, id).taught()
}

/// Notes that the player has finished this game's tutorial.
pub fn mark_tutorial_done(ctx: &mut Ctx<Parlor>, id: &str) {
    Records::store(ctx, &tutorial_key(id), &true);
    crate::game_center::on_tutorial_done(ctx, id);
}

/// Whether the player has played this game: finished a run, saved a score
/// or played a challenge, from anywhere in the parlor.
pub fn has_played(ctx: &mut Ctx<Parlor>, id: &str) -> bool {
    familiarity(ctx, id).played()
}

/// Notes that the player has played this game. Scores, challenge results
/// and the shared results screen call it; a game with none of those calls
/// it when a session ends.
pub fn mark_played(ctx: &mut Ctx<Parlor>, id: &str) {
    ctx.game.finish_story_scene(id);
    note_played(ctx, id);
}

/// Saves that the player has played this game before, without finishing
/// a story scene: for play found in the game's own saves.
pub fn note_played(ctx: &mut Ctx<Parlor>, id: &str) {
    if !Records::load::<bool>(ctx, &played_key(id)) {
        Records::store(ctx, &played_key(id), &true);
        crate::game_center::on_game_played(ctx, id);
    }
}

/// Whether a new player should be taught this game: never played and
/// never taught. Story mode skips the lesson when this is false.
pub fn needs_lesson(ctx: &mut Ctx<Parlor>, id: &str) -> bool {
    familiarity(ctx, id) == Familiarity::New
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;
    use crate::menus::testing::Base;
    use crate::testkit::press_action;
    use hearken::Headless;

    fn lesson() -> Lesson {
        let mut board = 20;
        Lesson::new("dummy", "Dummy", "Welcome to Dummy")
            .step(Step::new(
                "Left steps left. Step to board 18.",
                move |_ctx, a| match a {
                    ParlorAction::Left => {
                        board -= 1;
                        if board == 18 {
                            Reply::done("Board 18")
                        } else {
                            Reply::say(format!("Board {board}"))
                        }
                    }
                    _ => Reply::Nudge,
                },
            ))
            .step(Step::press("Space bowls.", ParlorAction::Primary, |_ctx| {
                "Strike".to_string()
            }))
            .outro("Play is ready")
    }

    fn open(lesson: Lesson) -> Headless<Parlor> {
        let mut h = Headless::new(Default::default(), Base);
        h.app.ctx.push(lesson);
        h.frame(0.0);
        h
    }

    #[test]
    fn steps_answer_and_advance() {
        let mut h = open(lesson());
        assert_eq!(
            h.spoken(),
            ["Welcome to Dummy. Left steps left. Step to board 18."]
        );
        h.clear();
        press_action(&mut h, ParlorAction::Up);
        assert_eq!(h.spoken(), ["Left steps left. Step to board 18."]);
        h.clear();
        press_action(&mut h, ParlorAction::Left);
        assert_eq!(h.spoken(), ["Board 19"]);
        h.clear();
        press_action(&mut h, ParlorAction::Left);
        assert_eq!(h.spoken(), ["Board 18. Space bowls."]);
        assert!(needs_lesson(&mut h.app.ctx, "dummy"));
        h.clear();
        press_action(&mut h, ParlorAction::Primary);
        assert_eq!(
            h.spoken(),
            ["Strike. Tutorial done. Play is ready. Enter to continue."]
        );
        // The lesson waits on its closing line until Enter.
        assert_eq!(h.app.top_name(), "lesson");
        assert!(tutorial_done(&mut h.app.ctx, "dummy"));
        h.clear();
        press_action(&mut h, ParlorAction::Repeat);
        assert_eq!(
            h.spoken(),
            ["Tutorial done. Play is ready. Enter to continue."]
        );
        h.press(Key::Return);
        assert_eq!(h.app.top_name(), "base");
        assert!(!needs_lesson(&mut h.app.ctx, "dummy"));
    }

    #[test]
    fn a_step_the_player_is_past_is_left_out() {
        let l = Lesson::new("dummy", "Dummy", "Intro.")
            .step(Step::press("Press Left.", ParlorAction::Left, |_| {
                String::new()
            }))
            .step(Step::press("Press Up.", ParlorAction::Up, |_| String::new()).skip_when(|_| true))
            .step(Step::press("Press Right.", ParlorAction::Right, |_| {
                String::new()
            }));
        let mut h = open(l);
        h.clear();
        press_action(&mut h, ParlorAction::Left);
        assert_eq!(h.spoken(), ["Press Right."]);
    }

    #[test]
    fn familiarity_moves_one_way_from_new() {
        let mut h = Headless::new(Default::default(), Base);
        let ctx = &mut h.app.ctx;
        assert_eq!(familiarity(ctx, "dummy"), Familiarity::New);
        assert!(needs_lesson(ctx, "dummy"));
        mark_tutorial_done(ctx, "dummy");
        assert_eq!(familiarity(ctx, "dummy"), Familiarity::Taught);
        assert!(!needs_lesson(ctx, "dummy") && !has_played(ctx, "dummy"));
        mark_played(ctx, "dummy");
        assert_eq!(familiarity(ctx, "dummy"), Familiarity::Settled);
        // A save from before the played flag: a score counts as played.
        let scores: std::collections::BTreeMap<String, u64> = [("a".to_string(), 1)].into();
        Records::store(ctx, "old/scores", &scores);
        assert_eq!(familiarity(ctx, "old"), Familiarity::Played);
        assert!(has_played(ctx, "old") && !tutorial_done(ctx, "old"));
    }

    #[test]
    fn repeat_says_the_step_again_and_escape_leaves() {
        let mut h = open(lesson());
        h.clear();
        press_action(&mut h, ParlorAction::Repeat);
        assert_eq!(h.spoken(), ["Left steps left. Step to board 18."]);
        h.press(Key::Escape);
        assert_eq!(h.app.top_name(), "base");
        assert!(!tutorial_done(&mut h.app.ctx, "dummy"));
    }

    /// A lesson of two drills that each have a sound of their own, and the
    /// count of times a sound has played.
    fn sounded() -> (Lesson, Rc<Cell<u32>>) {
        let played = Rc::new(Cell::new(0));
        let step = |prompt: &str, action| {
            let p = Rc::clone(&played);
            Step::press(prompt, action, |_| String::new()).start(move |_| p.set(p.get() + 1))
        };
        let lesson = Lesson::new("dummy", "Dummy", "Welcome to Dummy")
            .step(step("That bell is the door. Press Left.", ParlorAction::Left))
            .step(step("That horn is the boat. Press Right.", ParlorAction::Right));
        (lesson, played)
    }

    /// Opens `lesson` with a voice that says whether it is speaking, and
    /// is speaking now.
    fn open_reporting(lesson: Lesson) -> Headless<Parlor> {
        let mut h = Headless::new(Default::default(), Base);
        h.speech.borrow_mut().set_voice_speaking(Some(true));
        h.app.ctx.push(lesson);
        h.frame(0.0);
        h
    }

    /// The reporting voice finishes its line: runs frames until it reads
    /// quiet, then has it speaking again for the next line.
    fn hear_out(h: &mut Headless<Parlor>) {
        h.speech.borrow_mut().set_voice_speaking(Some(false));
        for _ in 0..600 {
            if !h.app.ctx.speech_busy() {
                break;
            }
            h.frame(0.1);
        }
        h.frame(0.1);
        h.speech.borrow_mut().set_voice_speaking(Some(true));
    }

    #[test]
    fn a_drills_sound_plays_after_its_line() {
        let (lesson, played) = sounded();
        let mut h = open_reporting(lesson);
        assert!(h.app.ctx.speech_busy(), "the opening is being said");
        for _ in 0..20 {
            h.frame(0.1);
        }
        assert_eq!(played.get(), 0, "not under the line");
        hear_out(&mut h);
        assert_eq!(played.get(), 1, "once the line is over");
        h.frame(1.0);
        assert_eq!(played.get(), 1, "and only once");
        // The next step's sound waits for its line too.
        press_action(&mut h, ParlorAction::Left);
        for _ in 0..20 {
            h.frame(0.1);
        }
        assert_eq!(played.get(), 1);
        hear_out(&mut h);
        assert_eq!(played.get(), 2);
    }

    #[test]
    fn a_drills_sound_plays_under_its_line_when_the_voice_cannot_say() {
        // The voice never says whether it is speaking (JAWS, older NVDA):
        // waiting would follow an estimate, so the sound plays at once.
        let (lesson, played) = sounded();
        let mut h = open(lesson);
        h.frame(0.1);
        assert_eq!(played.get(), 0, "while the voice may yet answer");
        for _ in 0..3 {
            h.frame(0.1);
        }
        assert!(h.app.ctx.speech_busy(), "the line is still going");
        assert_eq!(played.get(), 1, "but the sound has played");
    }

    #[test]
    fn a_key_before_the_line_is_over_plays_the_drills_sound_at_once() {
        let (lesson, played) = sounded();
        let mut h = open_reporting(lesson);
        // Not what the step asks for: the sound, then the step's nudge.
        press_action(&mut h, ParlorAction::Up);
        assert_eq!(played.get(), 1);
        hear_out(&mut h);
        assert_eq!(played.get(), 1, "not a second time");
        // Repeat says the step again, and its sound comes after the line.
        press_action(&mut h, ParlorAction::Repeat);
        for _ in 0..20 {
            h.frame(0.1);
        }
        assert_eq!(played.get(), 1);
        hear_out(&mut h);
        assert_eq!(played.get(), 2);
    }

    #[test]
    fn a_drills_sound_does_not_wait_for_a_voice_that_never_stops() {
        let (lesson, played) = sounded();
        // A voice that always says it is speaking.
        let mut h = open_reporting(lesson);
        for _ in 0..((START_WAIT_S / 0.5) as usize - 2) {
            h.frame(0.5);
        }
        assert_eq!(played.get(), 0, "it waits while the voice speaks");
        for _ in 0..4 {
            h.frame(0.5);
        }
        assert_eq!(played.get(), 1, "but no longer than the cap");
    }

    #[test]
    fn every_frame_runs_with_the_step_the_player_is_on() {
        let seen = Rc::new(std::cell::RefCell::new(Vec::new()));
        let s = Rc::clone(&seen);
        let mut h = open(lesson().every_frame(move |_ctx, at, _dt| s.borrow_mut().push(at)));
        assert_eq!(seen.borrow().last(), Some(&0), "it runs from the opening line");
        press_action(&mut h, ParlorAction::Left);
        press_action(&mut h, ParlorAction::Left);
        h.frame(0.1);
        assert_eq!(seen.borrow().last(), Some(&1));
    }

    #[test]
    fn help_names_f1_when_a_step_keeps_repeat_for_itself() {
        let mut h = open(lesson());
        h.clear();
        h.press(Key::F1);
        assert!(
            h.spoken()[0].contains("R says this step again."),
            "{:?}",
            h.spoken()
        );
        let step = Step::new("R reads the log.", |_ctx, _a| Reply::Say("Log".into())).own_repeat();
        let mut h = open(Lesson::new("dummy", "Dummy", "Hi").step(step));
        h.clear();
        h.press(Key::F1);
        assert!(
            h.spoken()[0].contains("F1 says this step again."),
            "{:?}",
            h.spoken()
        );
        assert!(!h.spoken()[0].contains("R says"), "{:?}", h.spoken());
    }

    #[test]
    fn then_runs_in_place_of_going_back() {
        let ran = Rc::new(Cell::new(false));
        let flag = Rc::clone(&ran);
        let mut h = open(lesson().then(move |ctx| {
            flag.set(true);
            ctx.pop();
        }));
        press_action(&mut h, ParlorAction::Left);
        press_action(&mut h, ParlorAction::Left);
        h.clear();
        press_action(&mut h, ParlorAction::Primary);
        assert_eq!(
            h.spoken(),
            ["Strike. Tutorial done. Play is ready. Enter to continue."]
        );
        assert!(!ran.get());
        h.press(Key::Return);
        assert!(ran.get());
    }

    #[test]
    fn each_needs_every_control() {
        let mut h = open(Lesson::new("dummy", "Dummy", "Hi").step(Step::each(
            "Left and Right.",
            vec![
                (
                    ParlorAction::Left,
                    Box::new(|_: &mut Ctx<Parlor>| "West".to_string()),
                ),
                (
                    ParlorAction::Right,
                    Box::new(|_: &mut Ctx<Parlor>| "East".to_string()),
                ),
            ],
            "Both ways",
        )));
        press_action(&mut h, ParlorAction::Left);
        press_action(&mut h, ParlorAction::Left);
        h.clear();
        press_action(&mut h, ParlorAction::Right);
        assert_eq!(
            h.spoken(),
            ["East. Both ways. Tutorial done. Enter to continue."]
        );
    }

    #[test]
    fn notes_go_on_with_enter() {
        let mut h = open(
            Lesson::new("dummy", "Dummy", "Hi")
                .step(Step::note("A rule."))
                .step(Step::press("Space.", ParlorAction::Primary, |_| {
                    "Done".into()
                })),
        );
        h.clear();
        h.press(Key::Return);
        assert_eq!(h.spoken(), ["Space."]);
    }

    /// A stand-in play screen: counts Space presses.
    struct Field {
        shots: u32,
        entered: Rc<Cell<u32>>,
    }

    impl State<Parlor> for Field {
        fn name(&self) -> &'static str {
            "field"
        }
        fn enter(&mut self, ctx: &mut Ctx<Parlor>) {
            self.entered.set(self.entered.get() + 1);
            ctx.say("Practice field.");
        }
        fn exit(&mut self, _ctx: &mut Ctx<Parlor>) {
            self.entered.set(self.entered.get() + 100);
        }
        fn handle_input(&mut self, ctx: &mut Ctx<Parlor>, event: &InputEvent) {
            if ctx.action_for(event) == Some(ParlorAction::Primary) {
                self.shots += 1;
                ctx.say("Shot.");
            }
        }
        fn help(&self, _ctx: &Ctx<Parlor>) -> String {
            String::new()
        }
        fn pad_keys(&self) -> &'static [hearken::PadKey] {
            const KEYS: &[hearken::PadKey] = &[(
                hearken::PadChord::plain(hearken::ControllerButton::RightTrigger),
                Key::Space,
            )];
            KEYS
        }
    }

    #[test]
    fn a_live_step_takes_its_screens_controller_keys() {
        let field = Live::new(Field {
            shots: 0,
            entered: Rc::new(Cell::new(0)),
        });
        let mut h = open(
            Lesson::new("dummy", "Dummy", "Hi")
                .step(field.step("Shoot once.", |f, _| (f.shots >= 1).then(|| "One".into()))),
        );
        h.connect_pad();
        h.clear();
        h.send(InputEvent::axis(hearken::ControllerAxis::TriggerRight, 32767));
        h.send(InputEvent::axis(hearken::ControllerAxis::TriggerRight, 0));
        assert_eq!(h.spoken(), ["Shot.", "One. Tutorial done. Enter to continue."]);
    }

    #[test]
    fn live_steps_run_the_game_screen_until_done() {
        let entered = Rc::new(Cell::new(0));
        let field = Live::new(Field {
            shots: 0,
            entered: Rc::clone(&entered),
        });
        let mut h = open(
            Lesson::new("dummy", "Dummy", "Hi")
                .step(field.step("Shoot once.", |f, _| (f.shots >= 1).then(|| "One".into())))
                .step(field.step("Shoot twice more.", |f, _| {
                    (f.shots >= 3).then(|| "Three".into())
                })),
        );
        assert_eq!(h.spoken(), ["Hi. Shoot once."]);
        h.clear();
        press_action(&mut h, ParlorAction::Primary);
        assert_eq!(h.spoken(), ["Shot.", "One. Shoot twice more."]);
        press_action(&mut h, ParlorAction::Primary);
        press_action(&mut h, ParlorAction::Primary);
        assert_eq!(h.app.top_name(), "lesson");
        h.press(Key::Return);
        assert_eq!(h.app.top_name(), "base");
        assert_eq!(entered.get(), 101);
    }

    /// What the live screen says as it is entered stays out of the
    /// transcript even once the transcript is full, so a reader of the new
    /// lines (the agent server) gets the intro and the step.
    #[test]
    fn a_live_screen_stays_unspoken_with_a_full_transcript() {
        let field = Live::new(Field {
            shots: 0,
            entered: Rc::new(Cell::new(0)),
        });
        let mut h = Headless::new(Default::default(), Base);
        for i in 0..hearken::TRANSCRIPT_CAP {
            h.app.ctx.say(format!("Line {i}."));
        }
        h.clear();
        let said = h.app.ctx.said;
        h.app.ctx.push(
            Lesson::new("dummy", "Dummy", "Hi")
                .lead("An errand")
                .step(field.step("Shoot once.", |f, _| (f.shots >= 1).then(|| "One".into()))),
        );
        h.frame(0.0);
        assert_eq!(h.spoken(), ["An errand. Hi. Shoot once."]);
        let new = (h.app.ctx.said - said) as usize;
        let t = &h.app.ctx.transcript;
        assert_eq!(t[t.len() - new..], ["An errand. Hi. Shoot once."]);
        assert!(
            !t.iter().any(|l| l == "Practice field."),
            "{:?}",
            &t[t.len() - 3..]
        );
    }

    #[test]
    fn scores_count_as_played() {
        let mut h = open(lesson());
        assert!(!has_played(&mut h.app.ctx, "other"));
        Records::record(&mut h.app.ctx, "other", "best", 3);
        assert!(has_played(&mut h.app.ctx, "other"));
    }

    #[test]
    fn a_drill_takes_the_shared_gestures() {
        let mut h = open(lesson());
        h.clear();
        h.gesture(Gesture::FLICK_LEFT);
        assert_eq!(h.spoken(), ["Board 19"]);
        h.gesture(Gesture::FLICK_LEFT);
        h.clear();
        // A tap is the status control, which this step does not ask for.
        h.gesture(Gesture::TAP);
        assert_eq!(h.spoken(), ["Space bowls."]);
        h.gesture(Gesture::DOUBLE_TAP);
        assert!(tutorial_done(&mut h.app.ctx, "dummy"));
        // A double tap again leaves the closing line.
        h.gesture(Gesture::DOUBLE_TAP);
        assert_eq!(h.app.top_name(), "base");
    }

    #[test]
    fn a_gesture_step_ends_on_its_gesture() {
        let hold = Gesture::TOUCH_AND_HOLD;
        let l = Lesson::new("dummy", "Dummy", "Intro.")
            .step(Step::gesture(
                format!("{} to pick up the lamp.", hold.instruction()),
                hold,
                |_| "Lamp in hand".to_string(),
            ))
            .step(Step::press("Press Right.", ParlorAction::Right, |_| {
                String::new()
            }));
        let mut h = open(l);
        let prompt = h.spoken()[0].clone();
        h.clear();
        h.gesture(Gesture::THREE_FINGER_TAP);
        assert_eq!(h.spoken().len(), 1);
        assert!(prompt.ends_with(&h.spoken()[0]));
        h.clear();
        h.gesture(hold);
        assert_eq!(h.spoken(), ["Lamp in hand. Press Right."]);
    }

    #[test]
    fn help_and_leaving_use_the_two_finger_flicks() {
        let mut h = open(lesson());
        h.clear();
        h.gesture(Gesture::TWO_FINGER_FLICK_UP);
        let help = h.spoken().join(" ");
        assert!(
            help.contains("Two-finger flick left says this step again."),
            "{help}"
        );
        assert!(
            help.contains("A two-finger flick down leaves the tutorial."),
            "{help}"
        );
        h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
        assert_eq!(h.app.top_name(), "base");
    }

    #[test]
    fn the_shared_controls_are_named_by_their_gestures() {
        let mut h = Headless::new(Default::default(), Base);
        let ctx = &mut h.app.ctx;
        ctx.set_uses_touch(true);
        assert_eq!(ctx.control_name(ParlorAction::Primary), "double tap");
        assert_eq!(ctx.control_name(ParlorAction::Secondary), "triple tap");
        assert_eq!(ctx.control_name(ParlorAction::Status), "tap");
        assert_eq!(
            ctx.control_prompt(ParlorAction::Hint),
            "Flick right with two fingers"
        );
        ctx.set_uses_touch(false);
        assert_eq!(ctx.control_name(ParlorAction::Primary), "Space");
    }
}
