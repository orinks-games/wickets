//! Where the rail's music goes: the run's song writes itself live and
//! grows with how the run is played, never on a timer. A [`Director`]
//! decides when, and how much.
//!
//! # States
//!
//! The director holds the mood the song was last turned to, as a pair of
//! bands ([`Bands`]): tension (at ease, tense, dire) and energy (low, mid,
//! high). Each frame it reads the run's tension and energy, eased over a
//! few seconds, and adds up how far they have moved; a new sector adds a
//! little. Two kinds of change come of it ([`Change`]):
//!
//! - A **nudge**, once play has moved [`NUDGE_AT`] and at least
//!   [`NUDGE_GAP_S`] after the last change: the same key, lead and hook,
//!   the tempo and busyness a step toward the run's mood, perhaps a new
//!   sound for one harmony voice. No fill: it slips in.
//! - A **turn**, a new key, scale and lead with a fill, at least [`GAP_S`]
//!   after the last turn and [`TURN_AFTER_S`] after the last nudge: when
//!   [`NUDGES_PER_TURN`] nudges have built up, or when a new pair of bands
//!   has held long enough for [`NUDGES_BEFORE_TURN`] nudges toward it.
//!   While a new mood is still on trial, no turn comes at all.
//!
//! So a calm, steady stretch keeps its song, a run that builds grows into
//! something bigger step by step, and a hit or a single hunter does not
//! swing the music back and forth. Moments go to the layers and fills
//! instead: a boost asks for a fill, a slowdown pulse slows the band,
//! danger brings in its layer.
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
//! | Hunter drone | tense | high | danger |
//! | Crossing traffic | tense | mid | hurry |
//! | Bend | tense | mid | hurry |
//! | Blockade | dire | high | danger |
//! | Interceptor lock | dire | high | danger |
//! | Interceptor ram | dire | high | danger |
//! | Interceptor ahead | dire | high | danger |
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

/// How far the run's eased tension and energy must move, added up,
/// before the song is nudged.
pub const NUDGE_AT: f32 = 0.18;

/// The least time between two changes of any kind, in seconds.
pub const NUDGE_GAP_S: f64 = 12.0;

/// The least time from the last change to a turn, in seconds: a turn never
/// follows a nudge at once.
pub const TURN_AFTER_S: f64 = 16.0;

/// After this many nudges the song turns: small steps have added up.
pub const NUDGES_PER_TURN: u32 = 3;

/// How much a new sector counts toward a nudge.
pub const SECTOR_MOVE: f32 = 0.08;

/// How long the run's tension and energy take to ease as they rise, in
/// seconds.
const EASE_S: f64 = 3.0;

/// How long they take to ease as they fall: slower, so one hit does not
/// swing the song down and straight back up.
const EASE_FALL_S: f64 = 12.0;

/// How much each thing met well (a clean pass, a dodge, a kill, a pickup)
/// counts toward a nudge: steady good play moves the song on, slowly.
pub const PLAY_MOVE: f32 = 0.015;

/// Nudges toward a held change of mood, made while it held, that it needs
/// before it turns the song: the small steps come first. Nudges from
/// earlier play do not count toward it.
pub const NUDGES_BEFORE_TURN: u32 = 2;

/// The run's song and its director, carried from one sector to the next
/// so the music goes on growing instead of starting over.
#[derive(Clone, Debug)]
pub struct Carry {
    pub song: parlor_core::band::Song,
    pub director: Director,
}

/// What the director asks of the song.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// A small step toward the mood: same key, lead and hook.
    Nudge(Turn),
    /// A new key, scale and lead, with a fill.
    Turn(Turn),
}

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
    /// The sector the song was in.
    sector: Option<usize>,
    /// The least time between two mood turns.
    gap: f64,
    /// The run's tension and energy, eased.
    eased: Option<(f32, f32)>,
    /// How far they have moved since the last change.
    moved: f32,
    /// Time since the last change of any kind.
    since_change: f64,
    /// Nudges since the last turn.
    nudges: u32,
    /// Nudges made toward the pending mood while it held.
    toward: u32,
    /// Things met well so far in the run.
    played: Option<u32>,
}

/// `from` eased toward `to` over `dt` seconds: quickly as it rises,
/// slowly as it falls.
fn ease(from: f32, to: f32, dt: f64) -> f32 {
    let s = if to > from { EASE_S } else { EASE_FALL_S };
    from + (to - from) * (dt / s).min(1.0) as f32
}

/// Things met well in `run` so far: clean passes, dodges, kills, pickups
/// and priority traffic cleared.
fn met_well(run: &Run) -> u32 {
    let s = &run.stats;
    s.kills + s.pickups + s.dodges + s.threaded + s.priority_cleared
}

impl Director {
    /// A director for a song started in `run`'s mood now.
    pub fn new(run: &Run) -> Director {
        let mut d = Director::at(Bands::of(run.tension(), run.energy()));
        d.sector = run.current_sector;
        d.eased = Some((run.tension(), run.drive()));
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
            eased: None,
            moved: 0.0,
            since_change: 0.0,
            nudges: 0,
            toward: 0,
            played: None,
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

    /// Nudges since the last turn.
    pub fn nudges(&self) -> u32 {
        self.nudges
    }

    /// One frame of `dt` seconds of real time: the change to make now,
    /// from how the run is going.
    pub fn update(&mut self, run: &Run, dt: f64) -> Option<Change> {
        self.since_turn += dt;
        self.since_change += dt;
        let (t, e) = (run.tension(), run.drive());
        let (et, ee) = match self.eased {
            None => (t, e),
            Some((et, ee)) => (ease(et, t, dt), ease(ee, e, dt)),
        };
        if let Some((pt, pe)) = self.eased {
            self.moved += (et - pt).abs() + (ee - pe).abs();
        }
        self.eased = Some((et, ee));
        let played = met_well(run);
        if let Some(before) = self.played {
            self.moved += PLAY_MOVE * played.saturating_sub(before) as f32;
        }
        self.played = Some(played);
        if run.current_sector.is_some() && run.current_sector != self.sector {
            if self.sector.is_some() {
                self.moved += SECTOR_MOVE;
            }
            self.sector = run.current_sector;
        }
        let now = Bands::of(et, ee);
        // A new mood that holds: a nudge toward it first, then the turn.
        // A mood dropped while still on trial takes its nudges with it,
        // so they cannot build toward a turn after all.
        let held = if now == self.shown {
            self.pending = None;
            self.drop_trial();
            false
        } else {
            let held = match self.pending {
                Some((b, h)) if b == now => h + dt,
                _ => {
                    self.drop_trial();
                    0.0
                }
            };
            self.pending = Some((now, held));
            held >= HOLD_S
        };
        let built = self.nudges >= NUDGES_PER_TURN;
        // A mood change still on trial holds back even a built-up turn, so
        // a hit cannot cash in nudges that good play earned.
        let confirmed = self.toward >= NUDGES_BEFORE_TURN;
        let settled = !held || confirmed;
        if (built || (held && confirmed))
            && settled
            && self.since_turn >= self.gap
            && self.since_change >= TURN_AFTER_S
        {
            return Some(Change::Turn(self.turn_now(now)));
        }
        // Built up, only a held mood still nudges, toward its confirmation;
        // once confirmed, the turn waits its gap with no more nudges.
        if (self.moved >= NUDGE_AT || held)
            && self.since_change >= NUDGE_GAP_S
            && !confirmed
            && (!built || held)
        {
            self.moved = 0.0;
            self.since_change = 0.0;
            self.nudges += 1;
            if held {
                self.toward += 1;
            }
            return Some(Change::Nudge(Turn {
                tension: et,
                energy: ee,
            }));
        }
        None
    }

    /// Forgets the nudges made toward a mood that did not hold.
    fn drop_trial(&mut self) {
        self.nudges = self.nudges.saturating_sub(self.toward);
        self.toward = 0;
    }

    /// Turns the song to `now` at once.
    fn turn_now(&mut self, now: Bands) -> Turn {
        self.shown = now;
        self.pending = None;
        self.since_turn = 0.0;
        self.since_change = 0.0;
        self.moved = 0.0;
        self.nudges = 0;
        self.toward = 0;
        now.turn()
    }

    /// One frame of `dt` seconds of real time in the mood `now`, for the
    /// tutorial, whose steps set the mood outright: the turn to make, if
    /// the mood has changed and held.
    pub fn turn_to(&mut self, now: Bands, dt: f64) -> Option<Turn> {
        self.since_turn += dt;
        self.since_change += dt;
        if now == self.shown {
            self.pending = None;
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

const fn lesson_mood(
    tension: u8,
    energy: u8,
    intensity: f32,
    hurry: bool,
    danger: bool,
) -> LessonMood {
    LessonMood {
        bands: Bands { tension, energy },
        intensity,
        hurry,
        danger,
    }
}

/// The tutorial's moods, one for each step in order and one for its
/// closing line (see the module docs).
pub const LESSON_MOODS: [LessonMood; 13] = [
    lesson_mood(0, 0, 0.2, false, false),
    lesson_mood(0, 1, 0.4, false, false),
    lesson_mood(0, 1, 0.5, false, false),
    lesson_mood(1, 1, 0.6, true, false),
    lesson_mood(1, 2, 0.7, false, true),
    lesson_mood(1, 2, 0.7, false, true),
    lesson_mood(1, 1, 0.7, true, false),
    lesson_mood(1, 1, 0.7, true, false),
    lesson_mood(2, 2, 0.9, false, true),
    lesson_mood(2, 2, 0.9, false, true),
    lesson_mood(2, 2, 0.95, false, true),
    lesson_mood(2, 2, 1.0, false, true),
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
            self.score
                .start_song(ctx, &cues::SCORE, now.mood(), Some(plan));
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
