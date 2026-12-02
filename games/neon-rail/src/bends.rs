//! Bends in the rail. A built sector is a string of track pieces, straight
//! or bending left or right; the challenge corridor and the guided run
//! stay straight.
//!
//! # States
//!
//! Each [`Bend`] goes through these in order, on the run's clock:
//!
//! ```text
//! Ahead ──(BEND_WARN before)──> Warned ──(start)──> In ──(middle)──> Slid ──(end)──> Done
//!          warning tone,                 the outside      you slide one
//!          "Bend left."                  rail sings       lane outward,
//!                                                         or scrape the wall
//! ```
//!
//! At the middle the skimmer slides one lane toward the outside of the bend.
//! Already in the outside lane, it scrapes the wall and loses a little hull.
//! A boost running at the middle holds the lane. No arrival lands near the
//! middle of a bend, so the slide never takes a decision away.
//!
//! While a bend runs, arrivals far ahead are heard from its inside and
//! swing into their true lanes over the second half of their approach (the
//! screen places them; see [`Run::bend_swing`]).

use super::*;

/// How long before a bend its warning sounds.
pub const BEND_WARN: f64 = 1.6;
/// No arrival lands this close to a bend's middle.
pub const BEND_CLEAR: f64 = 0.9;
/// Hull lost scraping the wall.
pub const SCRAPE_DAMAGE: i32 = 6;

/// Where a bend is in its run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BendState {
    Ahead,
    Warned,
    In,
    Slid,
    Done,
}

/// One bend in the rail.
#[derive(Clone, Debug, PartialEq)]
pub struct Bend {
    pub start: f64,
    pub end: f64,
    /// -1 for a bend left, 1 for a bend right.
    pub dir: i32,
    pub state: BendState,
}

impl Bend {
    /// When the skimmer slides.
    pub fn middle(&self) -> f64 {
        (self.start + self.end) / 2.0
    }

    /// "left" or "right".
    pub fn side(&self) -> &'static str {
        if self.dir < 0 {
            "left"
        } else {
            "right"
        }
    }

    /// The lane toward the outside of the bend: the one you slide into,
    /// and the one that scrapes the wall.
    pub fn outside_lane(&self) -> usize {
        if self.dir < 0 {
            2
        } else {
            0
        }
    }
}

impl Run {
    /// Adds a bend `dir` (-1 left, 1 right) from `start` to `end`.
    pub fn push_bend(&mut self, start: f64, end: f64, dir: i32) {
        self.bends.push(Bend {
            start,
            end,
            dir: dir.signum(),
            state: BendState::Ahead,
        });
    }

    /// The bend the rail is in now.
    pub fn bend_now(&self) -> Option<&Bend> {
        self.bends
            .iter()
            .find(|b| self.t >= b.start && self.t < b.end)
    }

    /// Whether an arrival at `resolve` would land too near a bend's middle.
    pub fn near_slide(&self, resolve: f64) -> Option<f64> {
        self.bends
            .iter()
            .map(|b| b.middle())
            .find(|m| (resolve - m).abs() < BEND_CLEAR)
    }

    /// How far toward the inside of the bend an arrival with `left` of its
    /// approach still to go is heard, in lanes: one and a half lanes while
    /// it is far, easing to none over the second half of its approach.
    /// Negative is left. Zero outside a bend.
    pub fn bend_swing(&self, left: f64) -> f32 {
        let Some(b) = self.bend_now() else {
            return 0.0;
        };
        let far = ((left - 0.5) / 0.5).clamp(0.0, 1.0) as f32;
        1.5 * far * b.dir as f32
    }

    /// One frame of the bends.
    pub(super) fn update_bends(&mut self) {
        for i in 0..self.bends.len() {
            let b = self.bends[i].clone();
            match b.state {
                BendState::Ahead if self.t >= b.start - BEND_WARN => {
                    self.bends[i].state = BendState::Warned;
                    let side = if b.dir < 0 { Lane::Left } else { Lane::Right };
                    self.notes.push(Note::LaneCue(cues::BEND_TONE, side));
                    if self.bend_unmet {
                        self.bend_unmet = false;
                        self.notes.push(Note::MeetBend);
                    }
                    if self.callouts {
                        self.say(format!("Bend {}.", b.side()));
                    }
                }
                BendState::Warned if self.t >= b.start => {
                    self.bends[i].state = BendState::In;
                    self.notes.push(Note::Bend(Some(b.dir)));
                }
                BendState::In if self.t >= b.middle() => {
                    self.bends[i].state = BendState::Slid;
                    self.slide(&b);
                }
                BendState::Slid if self.t >= b.end => {
                    self.bends[i].state = BendState::Done;
                    self.notes.push(Note::Bend(None));
                }
                _ => {}
            }
        }
    }

    /// The middle of a bend: slide one lane outward, scrape the wall, or
    /// hold the lane on a boost.
    fn slide(&mut self, b: &Bend) {
        if self.boost_active() {
            return;
        }
        let outside = b.outside_lane();
        if self.lane == outside {
            let lane = Lane::from_index(outside);
            self.notes.push(Note::LaneCue(cues::BEND_SCRAPE, lane));
            self.damage(SCRAPE_DAMAGE, "Wall scrape.", 3, false, lane);
            return;
        }
        self.lane = (self.lane as i32 - b.dir) as usize;
        let lane = Lane::from_index(self.lane);
        self.notes.push(Note::LaneCue(cues::BEND_SLIDE, lane));
        // As a shift does, the slide names your new lane.
        self.say(format!("{} lane.", sentence(lane.name())));
    }
}
