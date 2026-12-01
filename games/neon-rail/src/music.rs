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
//! and forth. Moments go to the layers and fills instead: a boost asks for
//! a fill, a slowdown pulse slows the band, danger brings in its layer.

use parlor_core::band::Turn;

use crate::rules::Run;

/// How long a new mood must hold before the song turns, in seconds.
pub const HOLD_S: f64 = 1.5;

/// The least time between two turns, in seconds.
pub const GAP_S: f64 = 12.0;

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
}

impl Director {
    /// A director for a song started in `run`'s mood now.
    pub fn new(run: &Run) -> Director {
        Director {
            shown: Bands::of(run.tension(), run.energy()),
            pending: None,
            since_turn: 0.0,
        }
    }

    /// The mood the song was last turned to.
    pub fn shown(&self) -> Bands {
        self.shown
    }

    /// One frame of `dt` seconds of real time: the turn to make now, if
    /// the run's mood has changed and held.
    pub fn update(&mut self, run: &Run, dt: f64) -> Option<Turn> {
        self.since_turn += dt;
        let now = Bands::of(run.tension(), run.energy());
        if now == self.shown {
            self.pending = None;
            return None;
        }
        let held = match self.pending {
            Some((b, t)) if b == now => t + dt,
            _ => 0.0,
        };
        self.pending = Some((now, held));
        if held >= HOLD_S && self.since_turn >= GAP_S {
            self.shown = now;
            self.pending = None;
            self.since_turn = 0.0;
            return Some(now.turn());
        }
        None
    }
}
