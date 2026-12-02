//! Where the rail's music goes: the run's song writes itself live, and
//! turns to a new key, scale, tempo and lead when the run's mood changes
//! for good. A [`Director`] decides when.
//!
//! # States
//!
//! The director holds the mood the song was last turned to, as a pair of
//! bands ([`Bands`]): tension (at ease, tense, dire) and energy (low, mid,
//! high). Each frame it reads the run's bands. A new pair that holds for
//! [`HOLD_S`] turns the song, but never sooner than [`GAP_S`] after the
//! last turn, so a hit or a single hunter does not swing the music back
//! and forth. The song also turns as each new sector begins, and after
//! [`DRIFT_S`] without a turn, so a steady run still moves on. Moments go to the layers and fills instead: a boost asks for
//! a fill, a slowdown pulse slows the band, danger brings in its layer.
//!
//! # The tutorial
//!
//! The tutorial has a song of its own ([`LessonMusic`]), the same every
//! time, in place of the title's music. Each step has a mood
//! ([`LESSON_MOODS`]): the layers follow it as the step begins, with a
//! fill, and the same director turns the song toward its bands.
//!
//! | Step | Tension | Energy | Layer |
//! |---|---|---|---|
//! | Lanes | at ease | low | |
//! | Tools | at ease | mid | |
//! | Friendly traffic | at ease | mid | |
//! | Fast passer | tense | mid | hurry |
//! | Debris | tense | high | danger |
//! | Blockade | dire | high | danger |
//! | Done | at ease | high | |

use hearken::Ctx;
use parlor_core::band::{Seed, SongPlan, Turn};
use parlor_core::score::{DANGER, HURRY};
use parlor_core::{Mood, Parlor, Score};

use crate::cues;
use crate::rules::Run;

/// How long a new mood must hold before the song turns, in seconds.
pub const HOLD_S: f64 = 1.5;

/// The least time between two turns, in seconds.
pub const GAP_S: f64 = 18.0;

/// The least time between two turns in the tutorial, whose steps are
/// short: each step's mood still turns the song.
pub const LESSON_GAP_S: f64 = 12.0;

/// After this long without a turn, the song turns anyway, in the same
/// mood: a new key and lead.
pub const DRIFT_S: f64 = 30.0;

/// A mood as bands: tension 0 at ease to 2 dire, energy 0 low to 2 high.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bands {
    pub tension: u8,
    pub energy: u8,
}

impl Bands {
    pub fn of(tension: f32, energy: f32) -> Bands {
        let band = |v: f32, lo: f32, hi: f32| {
            if v < lo {
                0
            } else if v < hi {
                1
            } else {
                2
            }
        };
        Bands {
            tension: band(tension, 0.35, 0.65),
            energy: band(energy, 0.4, 0.7),
        }
    }

    /// The turn this mood asks for: the middle of each band.
    pub fn turn(self) -> Turn {
        Turn {
            tension: 0.15 + 0.35 * f32::from(self.tension),
            energy: 0.15 + 0.35 * f32::from(self.energy),
        }
    }
}

/// Decides when the run's song turns.
#[derive(Clone, Debug)]
pub struct Director {
    /// The mood the song was last turned to (or started in).
    shown: Bands,
    /// A new mood, and how long it has held.
    pending: Option<(Bands, f64)>,
    /// Time since the last turn.
    since_turn: f64,
    /// The sector the song was in, to turn as a new one begins.
    sector: Option<usize>,
    /// The least time between two mood turns.
    gap: f64,
}

impl Director {
    /// A director for a song started in `run`'s mood now.
    pub fn new(run: &Run) -> Director {
        let mut d = Director::at(Bands::of(run.tension(), run.energy()));
        d.sector = run.current_sector;
        d
    }

    /// A director for a song started in the mood `shown` now.
    pub fn at(shown: Bands) -> Director {
        Director {
            shown,
            pending: None,
            since_turn: 0.0,
            sector: None,
            gap: GAP_S,
        }
    }

    /// A director for the tutorial's song, started in the mood `shown`:
    /// its turns may come [`LESSON_GAP_S`] apart.
    pub fn lesson(shown: Bands) -> Director {
        Director {
            gap: LESSON_GAP_S,
            ..Director::at(shown)
        }
    }

    /// The mood the song was last turned to.
    pub fn shown(&self) -> Bands {
        self.shown
    }

    /// One frame of `dt` seconds of real time: the turn to make now, if
    /// the run's mood has changed and held.
    pub fn update(&mut self, run: &Run, dt: f64) -> Option<Turn> {
        let now = Bands::of(run.tension(), run.energy());
        if run.current_sector.is_some() && run.current_sector != self.sector {
            // A new sector: the song turns as it begins.
            let first = self.sector.is_none();
            self.sector = run.current_sector;
            if !first {
                return Some(self.turn_now(now));
            }
        }
        self.turn_to(now, dt)
    }

    /// Turns the song to `now` at once.
    fn turn_now(&mut self, now: Bands) -> Turn {
        self.shown = now;
        self.pending = None;
        self.since_turn = 0.0;
        now.turn()
    }

    /// One frame of `dt` seconds of real time in the mood `now`: the turn
    /// to make, if the mood has changed and held.
    pub fn turn_to(&mut self, now: Bands, dt: f64) -> Option<Turn> {
        self.since_turn += dt;
        if now == self.shown {
            self.pending = None;
            if self.since_turn >= DRIFT_S {
                // Steady for a long while: the song moves on anyway.
                return Some(self.turn_now(now));
            }
            return None;
        }
        let held = match self.pending {
            Some((b, t)) if b == now => t + dt,
            _ => 0.0,
        };
        self.pending = Some((now, held));
        if held >= HOLD_S && self.since_turn >= self.gap {
            return Some(self.turn_now(now));
        }
        None
    }
}

/// The style the tutorial's song is written in.
pub const LESSON_STYLE: &str = "neon-rail/run";

/// What the tutorial's music does at one step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LessonMood {
    /// Where the song turns.
    pub bands: Bands,
    /// How much of the band plays, 0 to 1.
    pub intensity: f32,
    pub hurry: bool,
    pub danger: bool,
}

const fn lesson_mood(tension: u8, energy: u8, intensity: f32, hurry: bool, danger: bool) -> LessonMood {
    LessonMood {
        bands: Bands { tension, energy },
        intensity,
        hurry,
        danger,
    }
}

/// The tutorial's moods, one for each step in order and one for its
/// closing line (see the module docs).
pub const LESSON_MOODS: [LessonMood; 7] = [
    lesson_mood(0, 0, 0.2, false, false),
    lesson_mood(0, 1, 0.4, false, false),
    lesson_mood(0, 1, 0.5, false, false),
    lesson_mood(1, 1, 0.6, true, false),
    lesson_mood(1, 2, 0.7, false, true),
    lesson_mood(2, 2, 0.9, false, true),
    lesson_mood(0, 2, 1.0, false, false),
];

impl LessonMood {
    /// The mood at `step`, counting from 0. Past the last step it is the
    /// closing line's.
    pub fn at(step: usize) -> LessonMood {
        LESSON_MOODS[step.min(LESSON_MOODS.len() - 1)]
    }

    /// What the score's layers follow.
    pub fn mood(self) -> Mood {
        Mood::new(self.intensity)
            .with_flag(HURRY, self.hurry)
            .with_flag(DANGER, self.danger)
    }
}

/// The tutorial's music: its own song, following the step the player is
/// on. Silent until its first [`LessonMusic::frame`].
#[derive(Debug)]
pub struct LessonMusic {
    score: Score,
    director: Director,
    step: usize,
}

impl Default for LessonMusic {
    fn default() -> Self {
        LessonMusic {
            score: Score::new(),
            director: Director::at(LessonMood::at(0).bands),
            step: 0,
        }
    }
}

impl LessonMusic {
    pub fn new() -> LessonMusic {
        LessonMusic::default()
    }

    /// One frame of `dt` seconds with the player on `step`. The first
    /// frame starts the song in that step's mood, which stops the title's
    /// music. A new step plays a fill and moves the layers to its mood,
    /// and the song turns once that mood has held.
    pub fn frame(&mut self, ctx: &mut Ctx<Parlor>, step: usize, dt: f64) {
        let now = LessonMood::at(step);
        if !self.score.is_playing() {
            let plan = SongPlan::new(LESSON_STYLE, Seed::dated("neon-rail/tutorial"))
                .live()
                .for_lesson();
            self.score.start_song(ctx, &cues::SCORE, now.mood(), Some(plan));
            self.director = Director::lesson(now.bands);
            self.step = step;
        }
        if step != self.step {
            self.step = step;
            self.score.fill(ctx);
        }
        self.score.follow(ctx, now.mood(), dt);
        if let Some(turn) = self.director.turn_to(now.bands, dt) {
            self.score.turn(ctx, turn);
        }
    }

    /// Stops the song, as the tutorial closes.
    pub fn stop(&mut self, ctx: &mut Ctx<Parlor>) {
        self.score.stop(ctx);
    }

    /// The score, for tests.
    pub fn score(&self) -> &Score {
        &self.score
    }

    /// The mood the song was last turned to.
    pub fn shown(&self) -> Bands {
        self.director.shown()
    }
}
