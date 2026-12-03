//! What comes down the rail: the challenge build's authored corridor and
//! guided route, note for note, and the sector builder a Black Sky Run
//! uses for the routes the player picks.

use crate::rules::{
    Kind, Lane, Route, Run, Twist, APPROACH, BEND_CLEAR, BEND_WARN, BOOST_COOLDOWN, CROSS_STEP,
    HUNTER_MIN_APPROACH, PICKUP_APPROACH,
};

use Kind::*;
use Lane::{All, Center, Left, Right};

/// The original two-minute, six-sector corridor.
pub fn challenge(run: &mut Run) {
    run.push_sector(
        0.0,
        20.0,
        "Sector 1. Departure rail",
        "Calm commuter flow. Learn the route before congestion starts stacking.",
    );
    run.push_sector(
        20.0,
        40.0,
        "Sector 2. Freight merge",
        "Fast traffic begins to cut through the corridor.",
    );
    run.push_sector(
        40.0,
        60.0,
        "Sector 3. Signal tunnel",
        "Priority traffic arrives. Pressure rises faster now.",
    );
    run.push_sector(
        60.0,
        80.0,
        "Sector 4. Scrap spill",
        "Heavy blockers and unstable vehicles contest the lanes.",
    );
    run.push_sector(
        80.0,
        100.0,
        "Sector 5. Security cordon",
        "Dense mixed flow. Use emergency tools carefully.",
    );
    run.push_sector(
        100.0,
        120.0,
        "Sector 6. Extraction sprint",
        "Sustained overload conditions. Survive the final corridor.",
    );

    let p = PICKUP_APPROACH;
    let a = APPROACH;
    let script: &[(f64, Kind, Lane, i32, f64)] = &[
        (2.5, Flow, Center, 12, 1.7),
        (5.6, Salvage, Left, 60, p),
        (9.0, Debris, Right, 0, a),
        (12.6, FastPasser, Center, 18, 1.2),
        (16.8, Repair, Right, 16, p),
        (21.4, Drone, Left, 0, a),
        (24.8, Flow, Right, 14, 1.6),
        (28.2, FastPasser, Left, 22, 1.1),
        (31.6, Blockade, All, 0, 1.9),
        (35.1, HeavyBlocker, Center, 0, 2.1),
        (38.7, Salvage, Center, 75, p),
        (42.2, Priority, Right, 0, 1.3),
        (45.4, Debris, Left, 0, a),
        (48.6, Unstable, Center, 0, 1.8),
        (52.0, Flow, Left, 16, 1.5),
        (55.4, Repair, Center, 18, p),
        (58.6, FastPasser, Right, 24, 1.0),
        (62.0, HeavyBlocker, Left, 0, 2.2),
        (65.2, Drone, Right, 0, a),
        (68.4, Salvage, Center, 90, p),
        (71.6, Priority, Left, 0, 1.2),
        (74.8, Blockade, All, 0, 1.8),
        (78.0, Unstable, Right, 0, 1.7),
        (81.2, Flow, Right, 18, 1.5),
        (84.2, HeavyBlocker, Center, 0, 2.1),
        (87.2, FastPasser, Left, 26, 0.95),
        (90.2, Priority, Center, 0, 1.15),
        (93.4, Drone, Left, 0, a),
        (96.6, Repair, Right, 20, p),
        (99.5, Blockade, All, 0, 1.8),
        (102.2, Unstable, Left, 0, 1.6),
        (104.9, FastPasser, Right, 28, 0.9),
        (107.4, HeavyBlocker, Center, 0, 2.0),
        (110.3, Priority, Right, 0, 1.05),
        (113.0, Drone, Center, 0, a),
        (115.5, Salvage, Left, 110, p),
        (118.0, Blockade, All, 0, 1.7),
    ];
    for &(at, kind, lane, value, approach) in script {
        run.push_event(at, kind, lane, value, approach);
    }
}

/// The original guided route, with one blockade added so the boost chime
/// is taught before it is needed. The debris and the drone come down the
/// lane the earlier steps leave the player in.
pub fn tutorial(run: &mut Run) {
    run.push_sector(
        0.0,
        20.0,
        "Tutorial 1. Departure rail",
        "Learn lane movement and flow traffic.",
    );
    run.push_sector(
        20.0,
        40.0,
        "Tutorial 2. Tools and traffic",
        "Practice boost, rail gun, and pickups.",
    );
    run.push_sector(
        40.0,
        60.0,
        "Tutorial 3. Pressure recovery",
        "Priority traffic and stress recovery.",
    );
    let p = PICKUP_APPROACH;
    let script: &[(f64, Kind, Lane, i32, f64)] = &[
        (6.0, Flow, Center, 12, 2.2),
        (12.5, Debris, Center, 0, 2.4),
        (19.0, Repair, Left, 12, p),
        (26.0, Drone, Left, 0, 2.6),
        (33.5, HeavyBlocker, Left, 0, 2.6),
        (37.5, Blockade, All, 0, 2.0),
        (42.5, Priority, Right, 0, 2.2),
        (50.0, Salvage, Center, 80, p),
        (55.5, Unstable, Left, 0, 2.3),
    ];
    for &(at, kind, lane, value, approach) in script {
        run.push_event(at, kind, lane, value, approach);
    }
}

/// How often each kind turns up on a route.
fn weights(route: Route) -> &'static [(Kind, f64)] {
    match route {
        Route::Departure => &[
            (Flow, 3.0),
            (Salvage, 1.5),
            (Debris, 1.5),
            (FastPasser, 1.0),
            (Repair, 0.8),
            (Drone, 0.8),
        ],
        Route::Salvage => &[
            (Salvage, 4.0),
            (Repair, 2.0),
            (Flow, 2.0),
            (Debris, 1.5),
            (FastPasser, 1.0),
            (Drone, 1.0),
            (HeavyBlocker, 0.5),
            (Priority, 0.5),
        ],
        Route::Ambush => &[
            (Drone, 4.0),
            (Crossing, 0.6),
            (Unstable, 3.0),
            (Debris, 2.0),
            (HeavyBlocker, 1.5),
            (Blockade, 1.0),
            (Flow, 1.0),
            (Salvage, 0.5),
            (Repair, 0.5),
        ],
        Route::Storm => &[
            (FastPasser, 3.0),
            (Crossing, 1.2),
            (Flow, 2.0),
            (Priority, 2.0),
            (Debris, 2.0),
            (Unstable, 1.5),
            (HeavyBlocker, 1.0),
            (Blockade, 1.0),
            (Repair, 0.5),
        ],
        Route::Relay => &[
            (Flow, 3.0),
            (Priority, 2.0),
            (Salvage, 1.0),
            (Repair, 1.0),
            (Debris, 1.0),
        ],
        Route::Convoy => &[
            (Priority, 3.0),
            (Crossing, 0.8),
            (Flow, 2.0),
            (Debris, 1.5),
            (Drone, 1.5),
            (FastPasser, 1.2),
            (HeavyBlocker, 1.0),
            (Unstable, 1.0),
            (Salvage, 0.6),
            (Repair, 0.6),
            (Blockade, 0.5),
        ],
        // Traffic is diverted: nothing that eases stress but clean play.
        // Its blockades are placed, not drawn.
        Route::Intercept => &[
            (Drone, 3.5),
            (HeavyBlocker, 2.0),
            (Debris, 2.0),
            (Unstable, 1.5),
            (FastPasser, 1.5),
            (Crossing, 1.0),
            (Priority, 0.8),
        ],
        Route::Extraction => &[
            (Flow, 1.5),
            (Crossing, 1.2),
            (FastPasser, 2.0),
            (HeavyBlocker, 1.5),
            (Priority, 2.0),
            (Unstable, 1.5),
            (Debris, 1.5),
            (Drone, 1.5),
            (Blockade, 1.0),
            (Repair, 0.7),
            (Salvage, 0.7),
        ],
        Route::Standard | Route::Scripted => &[
            (Flow, 3.0),
            (Crossing, 1.0),
            (FastPasser, 2.0),
            (Debris, 2.0),
            (Drone, 2.0),
            (HeavyBlocker, 1.5),
            (Priority, 1.5),
            (Unstable, 1.0),
            (Salvage, 1.0),
            (Repair, 0.7),
            (Blockade, 0.6),
        ],
    }
}

/// Space between arrivals, and warning time, relative to a standard rush.
fn pacing(route: Route) -> (f64, f64) {
    match route {
        Route::Departure => (1.15, 1.1),
        Route::Salvage => (1.1, 1.0),
        Route::Relay => (1.25, 1.05),
        Route::Storm => (0.9, 0.8),
        Route::Ambush => (0.95, 0.95),
        Route::Extraction => (0.85, 0.9),
        Route::Convoy => (1.05, 1.0),
        Route::Intercept => (1.0, 0.95),
        Route::Standard | Route::Scripted => (1.0, 1.0),
    }
}

/// The original's warning time for each kind.
fn base_approach(kind: Kind) -> f64 {
    match kind {
        Debris | Drone | Hunter => APPROACH,
        // Until it passes the first lane; its sweep comes on top.
        Crossing => 1.9,
        Blockade => 1.9,
        Repair | Salvage => PICKUP_APPROACH,
        Flow => 1.6,
        FastPasser => 1.1,
        HeavyBlocker => 2.1,
        Priority => 1.25,
        Unstable => 1.7,
    }
}

/// What an arrival of `kind` is worth at `level`.
fn value_of(kind: Kind, level: usize) -> i32 {
    let step = level as i32;
    match kind {
        Flow => 12 + 2 * step,
        FastPasser => 18 + 2 * step,
        Salvage => 60 + 15 * step,
        Repair => 16 + 2 * step,
        _ => 0,
    }
}

/// How often an arrival brings a partner: none in the first two sectors,
/// then more the deeper the run goes.
pub fn pair_chance(level: usize) -> f64 {
    if level < 2 {
        0.0
    } else {
        (0.12 + 0.04 * (level - 2) as f64).min(0.4)
    }
}

/// How much more room than usual a pair keeps from the arrivals either
/// side of it, in seconds, so its right answer never runs into another.
pub const PAIR_CLEAR: f64 = 0.6;

/// Whether `at` falls during a bend or close to one: no pair lands there,
/// where joining a lane could mean the outside one.
fn near_bend(run: &Run, at: f64) -> bool {
    run.bends.iter().any(|b| at > b.start - BEND_WARN && at < b.end + 1.0)
}

/// A second arrival to land with one of `kind`, in another lane, needing
/// a different answer: a fast passer to join while a drone comes, debris
/// to leave while flow comes. Every pair leaves a lane that is safe. None
/// on Security intercept, which pairs its own hunters.
fn partner(run: &mut Run, kind: Kind, level: usize, intercept: bool) -> Option<Kind> {
    let choices: &[Kind] = match kind {
        FastPasser => &[Drone, Debris],
        Flow => &[Debris, Drone],
        Debris => &[FastPasser, Flow],
        Drone => &[FastPasser, Flow, Debris],
        Unstable => &[Flow],
        Salvage => &[Debris],
        _ => &[],
    };
    if intercept || choices.is_empty() || run.rng().unit() >= pair_chance(level) {
        return None;
    }
    Some(choices[run.rng().below(choices.len() as u32) as usize])
}

fn briefing(route: Route, pick: u32) -> &'static str {
    let lines: &[&str] = match route {
        Route::Departure => {
            &["Calm commuter flow. Learn the route before congestion starts stacking."]
        }
        Route::Standard => &[
            "Freight and commuter lines merge. Mixed traffic, steady pressure.",
            "A signal tunnel under the old transit spire. Expect a bit of everything.",
        ],
        Route::Salvage => &[
            "A scrap spill from a derailed hauler. Salvage everywhere, threats thin.",
            "The salvage unions left this line open. Pick it clean.",
        ],
        Route::Ambush => &[
            "Transit Authority hunters waiting in the dark. Drones inbound.",
            "Corporate security has armed the crossings. Keep the rail gun hot.",
        ],
        Route::Storm => &[
            "Ion storm over the partition wall. Warnings come late.",
            "The storm rail runs fast and blind. Short windows all the way.",
        ],
        Route::Relay => &[
            "A dead data relay stands beside the rail. Light traffic.",
            "The unknown signal is strongest here. Priority traffic carries it.",
        ],
        Route::Extraction => &["Sustained overload conditions. Survive the final corridor."],
        Route::Convoy => &[
            "The evacuation trains are moving under clean codes. Keep their lanes open.",
            "Hunters shadow the convoy through the dark districts. Every train you clear is a carriage of people out.",
            "The partition gates are open for ninety seconds. Get the trains through.",
        ],
        Route::Intercept => &[
            "Security has cleared the rail for you. Hunters in pairs.",
            "Operator Nine's own sector. The traffic is gone, and the drones are not.",
        ],
        Route::Scripted => &["The corridor."],
    };
    lines[pick as usize % lines.len()]
}

/// Lays the sector's bends: none in the first sector, then one, two or
/// three as the run goes deeper, each four to six seconds long, with
/// straight track between them.
fn bends(run: &mut Run, level: usize, start: f64, end: f64) {
    if level == 0 {
        return;
    }
    let count = (1 + level / 3).min(3);
    let room = end - start - 12.0;
    if room < 8.0 {
        return;
    }
    let slot = room / count as f64;
    for i in 0..count {
        let length = 4.0 + 2.0 * run.rng().unit();
        if slot < length + 3.0 {
            break;
        }
        let at = start + 6.0 + slot * i as f64 + (slot - length - 3.0) * run.rng().unit();
        let dir = if run.rng().below(2) == 0 { -1 } else { 1 };
        run.push_bend(at, at + length, dir);
    }
}

/// Builds sector `index` along `route` from `start`, adding its events to
/// the run. Gives the sector's end, name and briefing. A sector that ends
/// with the Interceptor's `chase` gets its chase after this end.
pub fn generate(
    run: &mut Run,
    index: usize,
    start: f64,
    route: Route,
    chase: bool,
) -> (f64, String, String) {
    // Difficulty climbs with every sector. Past the sixth or so (the
    // endless rail) it keeps climbing, more slowly, toward a floor a
    // practised ear can still read.
    let level = index + run.depth;
    let d = level as f64 * 1.2;
    let deep = (d - 7.0).max(0.0);
    let length = run
        .sector_length
        .unwrap_or_else(|| (30.0 + 4.0 * level as f64).min(48.0));
    let end = start + length;
    let (mut gap_mul, mut approach_mul) = pacing(route);
    let no_boost = run.twist == Some(Twist::NoBoost);
    if let Some(twist) = run.twist {
        gap_mul *= twist.gap_factor();
        approach_mul *= twist.warning_factor();
    }
    let gap = (3.4 - 0.3 * d).max(1.3 - 0.03 * deep).max(1.0) * gap_mul;
    let warn = (1.0 - 0.05 * d).max(0.65 - 0.01 * deep).max(0.5) * approach_mul;
    // The least warning anything gets: enough to hear a short call-out
    // and change lanes.
    let mut shortest = if deep > 0.0 { 0.8 } else { 0.95 };
    if run.twist == Some(Twist::Fog) {
        shortest *= 0.8;
    }
    let table = weights(route);
    let total: f64 = table.iter().map(|(_, w)| w).sum();

    let mut spawn = start + 3.0;
    let mut last_resolve = start;
    let mut last_blockade = f64::NEG_INFINITY;
    let intercept = route == Route::Intercept;
    // Security intercept's blockades: two, or three on a long sector.
    let mut blockades: Vec<f64> = if intercept && !no_boost {
        let n = if length > 40.0 { 3 } else { 2 };
        (1..=n)
            .map(|i| start + length * i as f64 / (n + 1) as f64)
            .collect()
    } else {
        Vec::new()
    };
    blockades.reverse();
    bends(run, level, start, end);
    loop {
        let mut roll = run.rng().unit() * total;
        let mut kind = table[0].0;
        for &(k, w) in table {
            if roll < w {
                kind = k;
                break;
            }
            roll -= w;
        }
        if blockades.last().is_some_and(|&at| spawn >= at) {
            blockades.pop();
            kind = Blockade;
        }
        if kind == Blockade && spawn - last_blockade < BOOST_COOLDOWN + 2.0 {
            kind = if intercept { Debris } else { Flow };
        }
        if kind == Blockade && no_boost {
            kind = HeavyBlocker;
        }
        // Crossing traffic comes from the third sector on.
        if kind == Crossing && level < 2 {
            kind = if intercept { Debris } else { Flow };
        }
        // From the third sector, and anywhere on an ambush, some drones
        // are hunters. On Security intercept, all of them.
        if kind == Drone && (level >= 2 || route == Route::Ambush || intercept) {
            let share = match route {
                Route::Intercept => 1.0,
                Route::Ambush => 0.5,
                _ => 0.35,
            };
            if run.rng().unit() < share {
                kind = Hunter;
            }
        }
        // Hunters come in pairs, and heavy blockers two abreast, on
        // Security intercept: the second arrives this much later.
        let pair = match kind {
            Hunter if intercept => 1.0,
            _ => 0.0,
        };
        let mut approach = (base_approach(kind) * warn).max(shortest);
        // What must stay clear before the arrival: for crossing traffic,
        // its whole sweep.
        let mut lead = 0.0;
        match kind {
            Hunter => approach = approach.max(HUNTER_MIN_APPROACH),
            Crossing => {
                lead = 2.0 * CROSS_STEP;
                approach += lead;
            }
            _ => {}
        }
        let mut resolve = spawn + approach;
        if resolve - lead < last_resolve + 0.95 {
            spawn += last_resolve + 0.95 - (resolve - lead);
            resolve = spawn + approach;
        }
        // Nothing lands near a bend's middle, where the skimmer slides.
        if let Some(middle) = run
            .bends
            .iter()
            .map(|b| b.middle())
            .find(|&m| m + BEND_CLEAR > resolve - lead && m - BEND_CLEAR < resolve + pair)
        {
            spawn += middle + BEND_CLEAR - (resolve - lead);
            resolve = spawn + approach;
        }
        if resolve + pair > end - 0.6 {
            break;
        }
        let lane = match kind {
            Blockade => All,
            Crossing => {
                if run.rng().below(2) == 0 {
                    Left
                } else {
                    Right
                }
            }
            _ => Lane::from_index(run.rng().below(3) as usize),
        };
        let value = value_of(kind, level);
        if kind == Blockade {
            last_blockade = spawn;
        }
        if kind == Hunter {
            // One hunter in four sidesteps an early shot; on Security
            // intercept, one in two.
            let odds = if intercept { 2 } else { 4 };
            let dodger = run.rng().below(odds) == 0;
            run.push_hunter(spawn, lane, approach, dodger);
            if pair > 0.0 {
                let other = Lane::from_index(
                    (lane.index().unwrap_or(1) + 1 + run.rng().below(2) as usize) % 3,
                );
                let dodger = run.rng().below(odds) == 0;
                run.push_hunter(spawn + pair, other, approach, dodger);
            }
        } else if kind == HeavyBlocker && intercept {
            // Two abreast, with `lane` the one left open.
            let open = lane.index().unwrap_or(1);
            for l in (0..3).filter(|&l| l != open) {
                run.push_event(spawn, kind, Lane::from_index(l), value, approach);
            }
        } else if let Some(partner) = (resolve - last_resolve >= PAIR_CLEAR + 0.95
            && !near_bend(run, resolve))
        .then(|| partner(run, kind, level, intercept))
        .flatten()
        {
            // Two at once, in different lanes, each needing its own answer.
            // Both are called out together and land together, on the
            // longer of their warnings, so neither is rushed.
            let other =
                Lane::from_index((lane.index().unwrap_or(1) + 1 + run.rng().below(2) as usize) % 3);
            let theirs = (base_approach(partner) * warn).max(shortest);
            let both = approach.max(theirs);
            let spawn = resolve - both;
            run.push_event(spawn, kind, lane, value, both);
            run.push_event(spawn, partner, other, value_of(partner, level), both);
            // Nothing else lands close after a pair either.
            last_resolve = resolve + PAIR_CLEAR;
        } else {
            run.push_event(spawn, kind, lane, value, approach);
        }
        last_resolve = last_resolve.max(resolve + pair);
        spawn += gap * (0.8 + 0.45 * run.rng().unit());
    }
    if route == Route::Extraction
        && !no_boost
        && end - last_resolve > 2.5
        && end - 2.6 - last_blockade > 7.0
    {
        run.push_event(end - 2.6, Blockade, All, 0, 1.8);
    }

    let pick = run.rng().below(8);
    let name = format!("Sector {}. {}", index + 1, route.name());
    let mut text = briefing(route, pick).to_string();
    if chase {
        text.push_str(" The Interceptor waits at the end.");
    }
    (end, name, text)
}
