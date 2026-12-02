//! The Interceptor: Security's chase craft, the first thing on the rail that
//! comes from behind and stays with you. It ends every Security intercept
//! sector, a cold start's last sector and every fifth sector of the endless
//! rail, never the Black Sky extraction sprint.
//!
//! # States
//!
//! ```text
//!             ┌──────────── lock ends (hit if you stayed) ────────────┐
//!             v                                                       │
//! (arrives) Shadowing ──(its move, 1st, 3rd...)──> Locking ───────────┘
//!     ^       │  ^
//!     │       │  └──── ram ends with you in its lane (a hit) ────┐
//!     │       └──(its move, 2nd, 4th...)──> Ramming ─────────────┘
//!     │                                       │ you shifted out
//!     │                                       v
//!     └──── window ends, or a hit leaves ── Ahead ──(last hit)──> Destroyed
//!             it armor                        ^
//!                                             └── a slowdown pulse, from
//!                                                 Shadowing, Locking or Ramming
//! ```
//!
//! Its moves alternate (lock, ram, lock, ram) rather than being drawn, so a
//! chase is the same for every pilot who flies it the same way. If the
//! sector ends first, it breaks off. No arrival lands during a chase: its
//! sector's traffic ends where the chase begins.
//!
//! The chase speaks only its hits. Its states are sounds: a muffled engine
//! behind you in its lane, rising beeps in your lane, an engine surge, and
//! a clear, bright engine once it is ahead. S and H name where it is.

use super::*;

/// How long the chase runs at the end of its sector, in seconds.
pub const CHASE_S: f64 = 24.0;
/// How long it shadows you between moves.
pub const SHADOW_S: f64 = 2.8;
/// How long it waits before following a lane shift while shadowing.
pub const SHADOW_REACT: f64 = 0.6;
/// Its lock: shift out of its lane before the beeps end.
pub const LOCK_S: f64 = 1.3;
/// Its ram: shift out of its lane before the surge peaks.
pub const RAM_S: f64 = 1.0;
/// How long it stays ahead, where the rail gun always locks on it.
pub const AHEAD_S: f64 = 2.4;
/// How soon its sector ends once it is shot down.
pub const KILL_END_S: f64 = 2.0;
/// Rail gun hits it takes.
pub const ARMOR: u8 = 2;
/// Hull lost to its lock and its ram.
pub const LOCK_DAMAGE: i32 = 14;
pub const RAM_DAMAGE: i32 = 20;

/// What the Interceptor is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chase {
    /// Behind you in a lane, following your shifts a beat late.
    Shadowing,
    /// Locked on your lane: rising beeps.
    Locking,
    /// Surging up its lane to ram you.
    Ramming,
    /// Shot past you and ahead: the rail gun always locks on it.
    Ahead,
    /// Shot down.
    Destroyed,
    /// The sector ended before you shot it down.
    BrokeOff,
}

impl Chase {
    /// Whether it is still on the rail.
    pub fn is_live(self) -> bool {
        !matches!(self, Chase::Destroyed | Chase::BrokeOff)
    }

    /// Where it is, for the status key: behind or ahead.
    pub fn place(self) -> &'static str {
        match self {
            Chase::Ahead => "ahead",
            _ => "behind",
        }
    }
}

/// The Interceptor on the rail.
#[derive(Clone, Debug, PartialEq)]
pub struct Interceptor {
    pub state: Chase,
    /// Its lane, 0 left to 2 right.
    pub lane: usize,
    /// When its state ends.
    pub until: f64,
    pub armor: u8,
    /// Moves made, to alternate lock and ram.
    moves: u32,
    /// When it next follows your lane while shadowing.
    next_follow: f64,
    /// The sector it hunts in.
    pub sector: usize,
}

impl Interceptor {
    /// A status line: "Interceptor behind, center."
    pub fn status(&self) -> String {
        format!(
            "Interceptor {}, {}.",
            self.state.place(),
            Lane::from_index(self.lane).name()
        )
    }
}

impl Run {
    /// Whether sector `index` along `route` ends with the Interceptor.
    pub fn chase_due(&self, index: usize, route: Route) -> bool {
        if route == Route::Intercept {
            return true;
        }
        match self.mode {
            Mode::ColdStart => index + 1 == COLD_START_SECTORS,
            Mode::Endless => (index + 1).is_multiple_of(5),
            _ => false,
        }
    }

    /// The chase's state now, if one is running or ran this sector.
    pub fn interceptor(&self) -> Option<&Interceptor> {
        self.chase.as_ref()
    }

    /// One frame of the chase: it arrives as its sector's chase begins,
    /// moves, and breaks off when the sector ends.
    pub(super) fn update_chase(&mut self) {
        let Some(index) = self.current_sector else {
            return;
        };
        let Some(start) = self.sectors.get(index).and_then(|s| s.chase) else {
            return;
        };
        if self.t < start {
            return;
        }
        if self.chase.as_ref().is_none_or(|c| c.sector != index) {
            // Behind you, one lane over, so its first lock is heard moving in.
            let lane = if self.lane == 1 { 0 } else { 1 };
            self.chase = Some(Interceptor {
                state: Chase::Shadowing,
                lane,
                until: self.t + SHADOW_S,
                armor: ARMOR,
                moves: 0,
                next_follow: self.t + SHADOW_REACT,
                sector: index,
            });
            self.notes
                .push(Note::Chase(Chase::Shadowing, Lane::from_index(lane)));
            if self.chase_unmet {
                self.chase_unmet = false;
                self.notes.push(Note::MeetChase);
            }
            return;
        }
        let Some(c) = self.chase.clone() else {
            return;
        };
        match c.state {
            Chase::Shadowing => {
                let end = self.sectors[index].end;
                let ram = c.moves % 2 == 1;
                let takes = if ram { RAM_S } else { LOCK_S };
                if self.t >= c.until && end - self.t < takes {
                    // Too late in the sector for its move to land: it
                    // shadows you until it breaks off.
                    self.chase.as_mut().expect("chase").until = end;
                } else if self.t >= c.until {
                    let ram = c.moves % 2 == 1;
                    let c = self.chase.as_mut().expect("chase");
                    c.moves += 1;
                    if ram {
                        c.state = Chase::Ramming;
                        c.until = self.t + RAM_S;
                    } else {
                        // It locks on the lane you are in now.
                        c.state = Chase::Locking;
                        c.lane = self.lane;
                        c.until = self.t + LOCK_S;
                    }
                    let (state, lane) = (c.state, c.lane);
                    self.notes.push(Note::Chase(state, Lane::from_index(lane)));
                } else if c.lane != self.lane && self.t >= c.next_follow {
                    // One lane at a time toward you.
                    let c = self.chase.as_mut().expect("chase");
                    c.lane = if c.lane < self.lane {
                        c.lane + 1
                    } else {
                        c.lane - 1
                    };
                    c.next_follow = self.t + SHADOW_REACT;
                    let lane = c.lane;
                    self.notes
                        .push(Note::Chase(Chase::Shadowing, Lane::from_index(lane)));
                } else if c.lane == self.lane {
                    self.chase.as_mut().expect("chase").next_follow = self.t + SHADOW_REACT;
                }
            }
            Chase::Locking if self.t >= c.until => {
                let lane = Lane::from_index(c.lane);
                if self.lane == c.lane {
                    self.damage(LOCK_DAMAGE, "Hit by the Interceptor.", 8, false, lane);
                } else {
                    self.dodged(30, "", lane);
                }
                self.shadow_again();
            }
            Chase::Ramming if self.t >= c.until => {
                let lane = Lane::from_index(c.lane);
                if self.lane == c.lane {
                    self.damage(RAM_DAMAGE, "Rammed.", 10, false, lane);
                    self.shadow_again();
                } else {
                    // It shoots past you and is ahead, in the open.
                    self.go_ahead();
                }
            }
            Chase::Ahead if self.t >= c.until => self.shadow_again(),
            _ => {}
        }
    }

    /// Back behind you, in the lane it was in.
    fn shadow_again(&mut self) {
        let t = self.t;
        let Some(c) = self.chase.as_mut() else {
            return;
        };
        c.state = Chase::Shadowing;
        c.until = t + SHADOW_S;
        c.next_follow = t + SHADOW_REACT;
        let lane = c.lane;
        self.notes
            .push(Note::Chase(Chase::Shadowing, Lane::from_index(lane)));
    }

    fn go_ahead(&mut self) {
        let t = self.t;
        let Some(c) = self.chase.as_mut() else {
            return;
        };
        c.state = Chase::Ahead;
        c.until = t + AHEAD_S;
        let lane = c.lane;
        self.notes
            .push(Note::Chase(Chase::Ahead, Lane::from_index(lane)));
    }

    /// A slowdown pulse forces it past you, whatever it was doing.
    pub(super) fn pulse_chase(&mut self) {
        if self
            .chase
            .as_ref()
            .is_some_and(|c| matches!(c.state, Chase::Shadowing | Chase::Locking | Chase::Ramming))
        {
            self.go_ahead();
        }
    }

    /// Whether a shot goes to the Interceptor: it is ahead.
    pub(super) fn chase_target(&self) -> bool {
        self.chase.as_ref().is_some_and(|c| c.state == Chase::Ahead)
    }

    /// The rail gun hits the Interceptor ahead: it loses armor and drops
    /// back, or goes down.
    pub(super) fn shoot_chase(&mut self) {
        let Some(c) = self.chase.as_mut() else {
            return;
        };
        c.armor = c.armor.saturating_sub(1);
        let lane = Lane::from_index(c.lane);
        if c.armor == 0 {
            c.state = Chase::Destroyed;
            let sector = c.sector;
            self.notes.push(Note::Chase(Chase::Destroyed, lane));
            // Nothing else arrives in a chase, so the sector ends soon
            // after the kill rather than leaving the rail empty.
            if sector + 1 == self.sectors.len() {
                let end = &mut self.sectors[sector].end;
                *end = end.min(self.t + KILL_END_S);
            }
            self.stats.kills += 1;
            self.stats.interceptors += 1;
            self.reduce_stress(15);
            self.reward(400, "Interceptor down.");
        } else {
            self.notes.push(Note::LaneCue(cues::INTERCEPTOR_HIT, lane));
            self.reward(80, "Armor hit.");
            self.shadow_again();
        }
    }

    /// The sector ended with it still on the rail: it breaks off.
    pub(super) fn end_chase(&mut self, sector: usize) {
        if let Some(c) = self.chase.as_mut() {
            if c.sector == sector && c.state.is_live() {
                c.state = Chase::BrokeOff;
                let lane = Lane::from_index(c.lane);
                self.notes.push(Note::Chase(Chase::BrokeOff, lane));
            }
        }
    }
}
