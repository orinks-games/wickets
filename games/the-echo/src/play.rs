//! Tuning a rank of the Echo's pipes: the play screen.

use hearken::text::sentence_start;
use hearken::touch::{Haptic, TouchMode};
use hearken::{Ctx, InputEvent, Key, Sound, State};
use parlor_core::menus::{self, labels, Back, Leave, Results};
use parlor_core::pace::{self, Pace, RunClock};
use parlor_core::{Challenge, Pages, Parlor, ParlorAction, Period, ScoreResult};

use crate::challenge::{self, Plan, CHALLENGES_NAME};
use crate::progress::{self, Progress};
use crate::rules::{
    clock_words, note_name, pipes_words, points_words, run_seed, steps_words, Ev, Layout, Rank,
    PRACTICE, RANK, TIMED_SECONDS,
};
use crate::{sound, HELP, ID, TITLE_NAME};

/// The play screen's `State::name`.
pub const PLAY_NAME: &str = "the_echo_play";

/// Seconds the true note plays alone when asked for.
pub const ALONE: f64 = 2.5;
/// Seconds between the notes of the Echo's tune.
pub const TUNE_GAP: f64 = 0.45;
/// Seconds from the end of the tune to the results.
pub const END_PAUSE: f64 = 2.5;
/// Seconds from time up to the results in one-minute tuning.
pub const TIMED_END_PAUSE: f64 = 1.5;

/// What kind of rank the screen is tuning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The evening's tuning, scored.
    Rank,
    /// One-minute tuning: tune as many pipes as possible in 1 minute.
    Timed,
    /// The practice rank: hints are free, and nothing is scored.
    Practice,
    /// A challenge rank.
    Challenge(Period),
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Mode::Rank => "Evening tuning",
            Mode::Timed => "One-minute tuning",
            Mode::Practice => "Practice rank",
            Mode::Challenge(period) => challenge::name(period),
        }
    }
}

pub struct Tuning {
    pub rank: Rank,
    pub mode: Mode,
    challenge: Option<Challenge>,
    /// The pipe's held tone and its true note's, while tuning.
    pipe_tone: Sound,
    true_tone: Sound,
    /// Seconds left of the true note playing alone.
    alone: Option<f64>,
    /// The Echo's tune still to play: seconds to wait, pipe index.
    tune: Vec<(f64, usize)>,
    /// Seconds until the results, once the tune has played or time is up.
    ending: Option<f64>,
    /// Game clock for one-minute tuning: pace and speech hold.
    clock: RunClock,
    /// Seconds left on the clock in one-minute tuning.
    time_left: f64,
    warned_30: bool,
    warned_10: bool,
    /// In the tutorial: a tuned rank reads no results.
    in_lesson: bool,
    /// S, in layers: a second press reads the rest.
    status_key: parlor_core::StatusKey,
}

impl Tuning {
    pub fn new(mode: Mode) -> Tuning {
        Tuning::with_seed(mode, run_seed())
    }

    pub fn with_seed(mode: Mode, seed: u64) -> Tuning {
        let rank = match mode {
            Mode::Timed => Rank::timed(seed),
            Mode::Practice => Rank::new(PRACTICE, seed),
            _ => Rank::new(RANK, seed),
        };
        Tuning::on(mode, rank)
    }

    fn on(mode: Mode, rank: Rank) -> Tuning {
        Tuning {
            rank,
            mode,
            challenge: None,
            pipe_tone: Sound::NONE,
            true_tone: Sound::NONE,
            alone: None,
            tune: Vec::new(),
            ending: None,
            clock: RunClock::default(),
            time_left: if mode == Mode::Timed {
                TIMED_SECONDS
            } else {
                0.0
            },
            warned_30: false,
            warned_10: false,
            in_lesson: false,
            status_key: Default::default(),
        }
    }

    /// The run's game clock, for tests.
    pub fn clock(&self) -> &RunClock {
        &self.clock
    }

    /// Seconds left on the clock in one-minute tuning.
    pub fn time_left(&self) -> f64 {
        self.time_left
    }

    /// A rank of the challenge's.
    pub fn challenge(ch: Challenge) -> Tuning {
        let plan = Plan::for_challenge(&ch);
        let mut t = Tuning::on(Mode::Challenge(ch.period), plan.rank());
        t.challenge = Some(ch);
        t
    }

    /// The tutorial's rank: these pipes, and no results at the end.
    pub fn lesson_rank(layout: Layout, pipes: &[(i32, i32)]) -> Tuning {
        let mut t = Tuning::on(Mode::Practice, Rank::fixed(layout, pipes));
        t.in_lesson = true;
        t
    }

    fn key(ctx: &Ctx<Parlor>, action: ParlorAction) -> String {
        ctx.control_name(action)
    }

    /// Every control, in a few sentences.
    pub fn controls(&self, ctx: &Ctx<Parlor>) -> String {
        let k = |a| Self::key(ctx, a);
        if self.mode == Mode::Timed {
            return format!(
                "{} and {} raise and lower the pipe, and {} sets it once the wobble is still. {} plays the true note alone, {} checks your status and time left, {} repeats the pipe. {}",
                sentence_start(&k(ParlorAction::Up)),
                k(ParlorAction::Down),
                sentence_start(&k(ParlorAction::Primary)),
                sentence_start(&k(ParlorAction::Secondary)),
                k(ParlorAction::Status),
                k(ParlorAction::Repeat),
                ctx.keys_or_touch("Escape pauses.", "A two-finger flick down pauses.")
            );
        }
        format!(
            "{} and {} raise and lower the pipe, and {} sets it once the wobble is still. {} and {} step down and up the rank. {} plays the true note alone, {} checks your status, {} repeats the pipe, {} tells you which way it is out. {}",
            sentence_start(&k(ParlorAction::Up)),
            k(ParlorAction::Down),
            sentence_start(&k(ParlorAction::Primary)),
            sentence_start(&k(ParlorAction::Left)),
            k(ParlorAction::Right),
            sentence_start(&k(ParlorAction::Secondary)),
            k(ParlorAction::Status),
            k(ParlorAction::Repeat),
            k(ParlorAction::Hint),
            ctx.keys_or_touch("Escape pauses.", "A two-finger flick down pauses.")
        )
    }

    fn intro(&self) -> String {
        if self.mode == Mode::Timed {
            return "One-minute tuning. Tune as many pipes as you can in 1 minute. The slower the wobble, the nearer the pipe is to its note.".to_string();
        }
        let r = &self.rank;
        let hints = if r.layout.free_hints {
            " Hints are free here."
        } else {
            ""
        };
        format!(
            "{}. A rank of {}, low to high. The slower the wobble, the nearer the pipe is to its note.{hints}",
            self.mode.name(),
            pipes_words(r.pipes.len())
        )
    }

    /// The pipe now being tuned, in words.
    pub fn pipe_words(&self) -> String {
        let r = &self.rank;
        let p = r.pipe();
        let (pipe, of, note) = (r.cur + 1, r.pipes.len(), note_name(p.note));
        if self.mode == Mode::Timed {
            return format!("Pipe {pipe}, {note}.");
        }
        if p.tuned {
            format!("Pipe {pipe} of {of}, {note}, in tune.")
        } else {
            format!("Pipe {pipe} of {of}, {note}.")
        }
    }

    /// The status key, in layers. First: the pipe, whether it wobbles,
    /// and pipes in tune. A second press: the rank and the score.
    pub fn status_layers(&self) -> Vec<String> {
        let r = &self.rank;
        let p = r.pipe();
        let tuning = if p.tuned { "in tune" } else { "wobbling" };
        if self.mode == Mode::Timed {
            let pipe = r.cur + 1;
            let tuned = r.tuned();
            let left = clock_words(self.time_left);
            let first = format!("Pipe {pipe}, {tuning}, {tuned} tuned, {left} left.");
            let more = format!(
                "{}, {} tuned.",
                self.mode.name(),
                pipes_words(tuned)
            );
            return vec![first, more];
        }
        let (pipe, of, tuned) = (r.cur + 1, r.pipes.len(), r.tuned());
        let first = format!("Pipe {pipe} of {of}, {tuning}, {tuned} of {of} in tune.");
        let more = if self.mode == Mode::Practice {
            format!("{}, no score kept.", self.mode.name())
        } else {
            format!("{}, score {}.", self.mode.name(), r.score)
        };
        vec![first, more]
    }

    /// Every layer of the status key at once.
    pub fn status(&self) -> String {
        self.status_layers().join(" ")
    }

    /// The rank is tuned and the Echo has played it back, with a moment
    /// after the last note.
    pub fn played_back(&self) -> bool {
        self.rank.finished()
            && self.tune.is_empty()
            && self.ending.is_none_or(|left| left <= END_PAUSE - 1.0)
    }

    /// Starts or retunes the two held tones for the pipe now chosen. A
    /// pipe in tune holds one tone alone.
    fn sound_pipe(&mut self, ctx: &mut Ctx<Parlor>) {
        let p = *self.rank.pipe();
        if self.pipe_tone == Sound::NONE {
            self.pipe_tone = sound::hold(ctx, p.pitch());
        } else {
            ctx.audio
                .set_pitch_over(self.pipe_tone, p.pitch(), sound::GLIDE_MS);
        }
        if self.true_tone == Sound::NONE {
            self.true_tone = sound::hold(ctx, p.true_pitch());
        } else {
            ctx.audio
                .set_pitch_over(self.true_tone, p.true_pitch(), sound::GLIDE_MS);
        }
        let pipe_volume = if self.alone.is_some() {
            0.0
        } else {
            sound::TONE_VOLUME
        };
        ctx.audio.set_volume(self.pipe_tone, pipe_volume);
        let true_volume = if p.tuned && self.alone.is_none() {
            0.0
        } else {
            sound::TONE_VOLUME
        };
        ctx.audio.set_volume(self.true_tone, true_volume);
    }

    fn stop_tones(&mut self, ctx: &mut Ctx<Parlor>) {
        for s in [self.pipe_tone, self.true_tone] {
            if s != Sound::NONE {
                ctx.audio.stop(s, 150);
            }
        }
        self.pipe_tone = Sound::NONE;
        self.true_tone = Sound::NONE;
        self.alone = None;
    }

    fn voice(&mut self, ctx: &mut Ctx<Parlor>, evs: Vec<Ev>) {
        for ev in evs {
            match ev {
                Ev::Moved { up } => {
                    sound::play(ctx, sound::SLIDE);
                    ctx.rumble(if up {
                        hearken::rumble::Effect::sweep_right()
                    } else {
                        hearken::rumble::Effect::sweep_left()
                    });
                    self.sound_pipe(ctx);
                }
                Ev::Limit => ctx.say("The pipe will go no further that way."),
                Ev::Chose { .. } => {
                    if self.mode == Mode::Timed {
                        self.clock.reset();
                    }
                    self.sound_pipe(ctx);
                    let words = self.pipe_words();
                    ctx.say_queued(words);
                }
                Ev::End { first } => {
                    ctx.say(if first {
                        "This is the lowest pipe."
                    } else {
                        "This is the highest pipe."
                    });
                }
                Ev::SinglePipe => {
                    self.clock.asked();
                    ctx.say("One pipe at a time.");
                }
                Ev::NoHints => {
                    self.clock.asked();
                    ctx.say("No hints in one-minute tuning.");
                }
                Ev::InTune { points, .. } => {
                    sound::play(ctx, sound::IN_TUNE);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    ctx.haptic(Haptic::Success);
                    if self.mode == Mode::Practice {
                        ctx.say("In tune.");
                    } else if self.mode == Mode::Timed {
                        let tuned = self.rank.tuned();
                        ctx.say(format!("In tune. {tuned} tuned."));
                    } else {
                        ctx.say(format!(
                            "In tune. {}.",
                            sentence_start(&points_words(points))
                        ));
                    }
                }
                Ev::NotYet { near } => {
                    sound::play(ctx, sound::NOT_YET);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    ctx.haptic(Haptic::Warning);
                    let line = if near {
                        "Nearly. The wobble is slow, but it is still there."
                    } else {
                        "Not yet. The pipe still wobbles."
                    };
                    let cost = if self.rank.layout.free_hints || self.mode == Mode::Timed {
                        String::new()
                    } else {
                        format!(" That try cost {}.", points_words(crate::rules::TRY_COST))
                    };
                    // The tutorial says which way to go.
                    let way = match self.rank.pipe().off {
                        off if !self.in_lesson || off == 0 => String::new(),
                        off if off > 0 => format!(
                            " It is sharp: {} lowers it.",
                            Self::key(ctx, ParlorAction::Down)
                        ),
                        _ => format!(
                            " It is flat: {} raises it.",
                            Self::key(ctx, ParlorAction::Up)
                        ),
                    };
                    ctx.say(format!("{line}{way}{cost}"));
                }
                Ev::AlreadyTuned => {
                    let (l, r) = (
                        Self::key(ctx, ParlorAction::Left),
                        Self::key(ctx, ParlorAction::Right),
                    );
                    ctx.say(format!(
                        "This pipe is in tune. {} and {r} move to another.",
                        sentence_start(&l)
                    ));
                }
                Ev::Hint { sharp, steps } => {
                    sound::play(ctx, sound::HINT);
                    let way = if sharp { "Sharp" } else { "Flat" };
                    let fix = if sharp { "lower" } else { "raise" };
                    let cost = if self.rank.layout.free_hints {
                        String::new()
                    } else {
                        format!(" That hint cost {}.", points_words(crate::rules::HINT_COST))
                    };
                    ctx.say(format!(
                        "{way}, {} out. {} it.{cost}",
                        steps_words(steps),
                        sentence_start(fix)
                    ));
                }
                Ev::HintInTune => {
                    sound::play(ctx, sound::HINT);
                    let k = sentence_start(&Self::key(ctx, ParlorAction::Primary));
                    ctx.say(format!("In tune now. {k} sets it."));
                }
                Ev::RankTuned => {
                    self.stop_tones(ctx);
                    ctx.say_queued("Every pipe is in tune. The Echo is playing the rank back.");
                    self.tune = self
                        .rank
                        .tune
                        .iter()
                        .enumerate()
                        .map(|(i, &pipe)| (1.0 + i as f64 * TUNE_GAP, pipe))
                        .collect();
                }
            }
        }
    }

    fn play_tune(&mut self, ctx: &mut Ctx<Parlor>, dt: f64) {
        let mut due = Vec::new();
        self.tune.retain_mut(|(wait, pipe)| {
            *wait -= dt;
            if *wait <= 1e-9 {
                due.push(*pipe);
                false
            } else {
                true
            }
        });
        for pipe in due {
            let pitch = self.rank.pipes[pipe].true_pitch();
            sound::play_pitched(ctx, sound::NOTE, pitch);
        }
        if self.tune.is_empty() {
            sound::play(ctx, sound::RANK_TUNED);
            ctx.rumble(hearken::rumble::Effect::celebrate(1000));
            self.ending = Some(END_PAUSE);
        }
    }

    /// The rank is tuned: record it and read the results.
    fn finish(&mut self, ctx: &mut Ctx<Parlor>) {
        ctx.audio.set_bed(None);
        if let Some(ch) = self.challenge.take() {
            let pages = challenge::finish(ctx, &ch, &self.rank);
            let summary = challenge::summary(&ch, &self.rank);
            let mut results = Some(after_challenge(ch.period, summary, pages.clone()));
            ctx.replace(Pages::new(pages).then(move |ctx| {
                if let Some(results) = results.take() {
                    ctx.replace(results);
                }
            }));
            return;
        }
        let (summary, pages) = if self.mode == Mode::Practice {
            progress::save_other(ctx, &self.rank, true);
            (
                "Practice rank tuned.".to_string(),
                vec![format!(
                    "Practice rank tuned. {} in tune.",
                    sentence_start(&pipes_words(self.rank.tuned()))
                )],
            )
        } else if self.mode == Mode::Timed {
            let pace = self.clock.pace();
            let saved = progress::save_timed(ctx, &self.rank, pace);
            (
                timed_summary(&self.rank),
                timed_pages(ctx, &self.rank, pace, saved),
            )
        } else {
            let score = progress::save_rank(ctx, &self.rank);
            (result_summary(&self.rank), result_pages(&self.rank, score))
        };
        let mut results = Some(after_rank(self.mode, summary, pages.clone()));
        ctx.push(Pages::new(pages).then(move |ctx| {
            if let Some(results) = results.take() {
                ctx.pop_to_quiet(TITLE_NAME);
                ctx.push(results);
            }
        }));
    }
}

/// "Rank tuned: 6 pipes, 4 at the first try."
pub fn tuned_line(rank: &Rank) -> String {
    let perfect = match rank.perfect() {
        n if n > 0 && n == rank.pipes.len() => format!("all {n} at the first try without a hint"),
        0 => "none at the first try without a hint".to_string(),
        n => format!("{n} at the first try without a hint"),
    };
    format!("Rank tuned: {}, {perfect}.", pipes_words(rank.pipes.len()))
}

/// The one-line headline of an evening's tuning, the results menu's title.
pub fn result_summary(rank: &Rank) -> String {
    format!("Rank tuned. {}", sentence_start(&points_words(rank.score)))
}

/// The pages after an evening's tuning.
pub fn result_pages(rank: &Rank, saved: ScoreResult) -> Vec<String> {
    let score = match saved {
        ScoreResult::First => format!("{}, your first score.", points_words(rank.score)),
        ScoreResult::NewBest { previous } => format!(
            "{}, a new best, beating {previous}.",
            points_words(rank.score)
        ),
        ScoreResult::Short { best } => {
            format!("{}. Your best is {best}.", points_words(rank.score))
        }
    };
    vec![tuned_line(rank), sentence_start(&score)]
}

/// The one-line headline of a one-minute tuning run.
pub fn timed_summary(rank: &Rank) -> String {
    format!(
        "Time's up. {} tuned.",
        sentence_start(&pipes_words(rank.tuned()))
    )
}

/// "Time's up. 6 pipes tuned, 4 at the first try."
pub fn timed_line(rank: &Rank) -> String {
    let tuned = rank.tuned();
    if tuned == 0 {
        return "Time's up. No pipes tuned.".to_string();
    }
    let perfect = match rank.perfect() {
        n if n > 0 && n == tuned => format!("all {n} at the first try"),
        0 => "none at the first try".to_string(),
        n => format!("{n} at the first try"),
    };
    format!(
        "Time's up. {} tuned, {perfect}.",
        sentence_start(&pipes_words(tuned))
    )
}

/// The pages after a one-minute tuning run.
pub fn timed_pages(
    ctx: &mut Ctx<Parlor>,
    rank: &Rank,
    pace: Pace,
    saved: Option<ScoreResult>,
) -> Vec<String> {
    let mut pages = vec![timed_line(rank)];
    let relaxed = pace.separate();
    let record = match saved {
        Some(ScoreResult::First) if relaxed => Some("Your first relaxed best.".to_string()),
        Some(ScoreResult::First) => Some("Your first best.".to_string()),
        Some(ScoreResult::NewBest { previous }) if relaxed => {
            Some(format!("A new relaxed best, beating {previous}."))
        }
        Some(ScoreResult::NewBest { previous }) => Some(format!("A new best, beating {previous}.")),
        Some(ScoreResult::Short { best }) if relaxed => {
            Some(format!("Your relaxed best is {best}."))
        }
        Some(ScoreResult::Short { best }) => Some(format!("Your best is {best}.")),
        None => pace::best(ctx, ID, &pace.board(progress::TIMED_BOARD)).map(|best| {
            if relaxed {
                format!("Your relaxed best is {best}.")
            } else {
                format!("Your best is {best}.")
            }
        }),
    };
    if let Some(line) = record {
        pages.push(line);
    }
    pages
}

/// The results menu after an evening's tuning, one-minute tuning, or a practice rank.
pub fn after_rank(mode: Mode, summary: String, pages: Vec<String>) -> Results {
    let help = match mode {
        Mode::Practice => "Another practice rank, with new notes.",
        Mode::Timed => "Another minute on the clock, with new notes.",
        _ => "Another rank to tune, with new notes.",
    };
    Results::new(summary, pages, Back::Title(TITLE_NAME)).again(
        labels::PLAY_AGAIN,
        help,
        move |ctx| ctx.replace(Tuning::new(mode)),
    )
}

/// The results menu after a challenge rank.
pub fn after_challenge(period: Period, summary: String, pages: Vec<String>) -> Results {
    Results::new(summary, pages, Back::Challenges(CHALLENGES_NAME)).again(
        labels::challenge_again(period),
        "The same rank, straight away. Only your best result is kept.",
        move |ctx| {
            let ch = Challenge::current(ctx, ID, period);
            ctx.replace(Tuning::challenge(ch))
        },
    )
}

impl State<Parlor> for Tuning {
    fn visuals(&self, ctx: &Ctx<Parlor>) -> hearken::visuals::Scene {
        self.visual_scene(ctx)
    }

    fn name(&self) -> &'static str {
        PLAY_NAME
    }

    fn touch_mode(&self) -> TouchMode {
        TouchMode::Play
    }

    fn enter(&mut self, ctx: &mut Ctx<Parlor>) {
        if self.mode == Mode::Timed {
            self.clock = RunClock::start(ctx, ID);
        }
        sound::cellar_bed(ctx);
        self.sound_pipe(ctx);
        let intro = self.intro();
        ctx.say(intro);
        let pipe = self.pipe_words();
        ctx.say_queued(pipe);
        let new_here = !Progress::load(ctx).any();
        if new_here {
            let c = self.controls(ctx);
            ctx.say_queued(c);
        } else {
            let more = ctx.keys_or_touch(
                "F1 lists the controls.",
                "A two-finger flick up lists the controls.",
            );
            ctx.say_queued(more);
        }
    }

    fn exit(&mut self, ctx: &mut Ctx<Parlor>) {
        self.stop_tones(ctx);
        ctx.audio.set_bed(None);
    }

    fn resume(&mut self, ctx: &mut Ctx<Parlor>) {
        if self.rank.finished() {
            return;
        }
        if self.mode == Mode::Timed {
            self.clock.reset();
        }
        sound::cellar_bed(ctx);
        self.sound_pipe(ctx);
        let pipe = self.pipe_words();
        ctx.say(format!("Back in the cellar. {pipe}"));
    }

    fn handle_input(&mut self, ctx: &mut Ctx<Parlor>, event: &InputEvent) {
        if event.is_repeat() {
            return;
        }
        if self.rank.finished() {
            // The results follow the playback or time-up pause; say so rather than nothing.
            if !self.played_back() && matches!(event.pressed(), Some(Key::Escape | Key::Return)) {
                if self.mode == Mode::Timed {
                    ctx.say("Time's up.");
                } else {
                    ctx.say("The Echo is playing the rank back.");
                }
            }
            return;
        }
        let action = ctx.action_for(event);
        if action.is_none() && event.pressed() == Some(Key::Escape) {
            self.stop_tones(ctx);
            let leave = if self.challenge.is_some() {
                Leave::Challenge(CHALLENGES_NAME)
            } else {
                Leave::Title(TITLE_NAME)
            };
            menus::pause(ctx, HELP, leave);
            return;
        }
        let evs = match action {
            Some(ParlorAction::Up) => self.rank.nudge(true),
            Some(ParlorAction::Down) => self.rank.nudge(false),
            Some(ParlorAction::Left) => self.rank.choose(false),
            Some(ParlorAction::Right) => self.rank.choose(true),
            Some(ParlorAction::Primary) => self.rank.set(),
            Some(ParlorAction::Hint) => self.rank.hint(),
            Some(ParlorAction::Secondary) => {
                if self.mode == Mode::Timed {
                    self.clock.asked();
                }
                self.alone = Some(ALONE);
                self.sound_pipe(ctx);
                ctx.say("The true note alone.");
                return;
            }
            Some(ParlorAction::Status) => {
                if self.mode == Mode::Timed {
                    self.clock.asked();
                }
                let layers = self.status_layers();
                self.status_key.speak(ctx, layers);
                return;
            }
            Some(ParlorAction::Repeat) => {
                if self.mode == Mode::Timed {
                    self.clock.asked();
                }
                let p = self.pipe_words();
                ctx.say(p);
                return;
            }
            None => return,
        };
        self.voice(ctx, evs);
    }

    fn update(&mut self, ctx: &mut Ctx<Parlor>, dt: f64) {
        if let Some(left) = self.ending.as_mut() {
            *left -= dt;
            if *left <= 0.0 {
                self.ending = None;
                if !self.in_lesson {
                    self.finish(ctx);
                }
            }
            return;
        }
        if !self.tune.is_empty() {
            self.play_tune(ctx, dt);
            return;
        }
        if let Some(left) = self.alone.as_mut() {
            *left -= dt;
            if *left <= 0.0 {
                self.alone = None;
                self.sound_pipe(ctx);
            }
        }
        if self.mode == Mode::Timed && !self.rank.finished() {
            let game_dt = self.clock.game_dt(ctx, dt);
            self.time_left = (self.time_left - game_dt).max(0.0);
            if !self.warned_30 && self.time_left <= 30.0 && self.time_left > 10.0 {
                self.warned_30 = true;
                ctx.say_queued("30 seconds left.");
            }
            if !self.warned_10 && self.time_left <= 10.0 && self.time_left > 0.0 {
                self.warned_10 = true;
                ctx.haptic(Haptic::Warning);
                ctx.say_queued("10 seconds left.");
            }
            if self.time_left <= 0.0 {
                self.rank.finish_timed();
                self.stop_tones(ctx);
                sound::play(ctx, sound::RANK_TUNED);
                ctx.rumble(hearken::rumble::Effect::celebrate(1000));
                ctx.haptic(Haptic::Success);
                ctx.say("Time's up.");
                self.ending = Some(TIMED_END_PAUSE);
            }
        }
    }

    fn lines(&self, _ctx: &Ctx<Parlor>) -> Vec<String> {
        let r = &self.rank;
        if self.mode == Mode::Timed {
            return vec![
                self.mode.name().to_string(),
                format!("Time: {}", clock_words(self.time_left)),
                format!("Pipe: {}", r.cur + 1),
                format!("In tune: {}", r.tuned()),
            ];
        }
        let mut out = vec![
            self.mode.name().to_string(),
            format!("Pipe: {} of {}", r.cur + 1, r.pipes.len()),
            format!("In tune: {} of {}", r.tuned(), r.pipes.len()),
        ];
        if self.mode != Mode::Practice {
            out.push(format!("Score: {}", r.score));
        }
        out
    }

    fn help(&self, ctx: &Ctx<Parlor>) -> String {
        let mut text = format!("{} {}", self.pipe_words(), self.controls(ctx));
        if let Some(ch) = &self.challenge {
            text.push_str(&format!(
                " This is the {}, {}. Leaving from the pause menu does not count the rank.",
                ch.period.challenge_title().to_lowercase(),
                challenge::name(ch.period)
            ));
        }
        text
    }

    /// F1 during play: a long explanation is read as pages, with the game
    /// held still until they close.
    fn help_pressed(&mut self, ctx: &mut Ctx<Parlor>) {
        let help = self.help(ctx);
        parlor_core::explain(ctx, help);
    }
}

mod visuals_tuning;
