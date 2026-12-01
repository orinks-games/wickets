//! Every sound the game plays, by key, and the sound check's list of them
//! with what each one means. The keys are the asset contract: a recording
//! at `sounds/neon-rail/<path>.ogg` replaces a prototype with no code change.

// Traffic, hazards and pickups: loops heard while each one approaches.
pub const FLOW: &str = "neon-rail/traffic/flow";
pub const FAST: &str = "neon-rail/traffic/fast_passer";
pub const HEAVY: &str = "neon-rail/traffic/heavy_blocker";
pub const PRIORITY: &str = "neon-rail/traffic/priority";
pub const UNSTABLE: &str = "neon-rail/traffic/unstable";
pub const DEBRIS: &str = "neon-rail/hazard/debris";
pub const DRONE: &str = "neon-rail/hazard/drone";
pub const HUNTER: &str = "neon-rail/hazard/hunter";
pub const CROSSING: &str = "neon-rail/traffic/crossing";
pub const BLOCKADE: &str = "neon-rail/hazard/blockade";
pub const REPAIR: &str = "neon-rail/pickup/repair";
pub const SALVAGE: &str = "neon-rail/pickup/salvage";
/// Halloween's ghost car: the flow vehicle's pulse with a hollow whistle.
pub const GHOST_FLOW: &str = "neon-rail/traffic/ghost_flow";
/// A Friday night run's cargo crate: the salvage pulse with a bright chime.
pub const CARGO_CRATE: &str = "neon-rail/pickup/moon_shard";

// Alerts.
pub const PRIORITY_NOTICE: &str = "neon-rail/alert/priority_notice";
pub const STRESS_WARNING: &str = "neon-rail/alert/stress_warning";
pub const OVERLOAD: &str = "neon-rail/alert/overload_danger";
pub const RECOVERY: &str = "neon-rail/alert/recovery";
pub const BOOST_CHIME: &str = "neon-rail/alert/boost_chime";
/// A hunter drone hops into a new lane, heard from that lane.
pub const HUNTER_HOP: &str = "neon-rail/alert/hunter_hop";
/// A hunter drone has locked on and stops following.
pub const HUNTER_LOCK: &str = "neon-rail/alert/hunter_lock";
/// A hunter drone sidestepped a shot.
pub const HUNTER_DODGE: &str = "neon-rail/alert/hunter_dodge";

// The skimmer and its tools.
pub const SKIMMER: &str = "neon-rail/skimmer/hum";
pub const RATTLE: &str = "neon-rail/skimmer/rattle";
/// The Interceptor's engine behind you: low and muffled, in its lane.
pub const INTERCEPTOR_BEHIND: &str = "neon-rail/interceptor/behind";
/// Its engine once it is ahead: clear and bright.
pub const INTERCEPTOR_AHEAD: &str = "neon-rail/interceptor/ahead";
pub const INTERCEPTOR_LOCK: &str = "neon-rail/interceptor/lock";
pub const INTERCEPTOR_RAM: &str = "neon-rail/interceptor/ram";
pub const INTERCEPTOR_HIT: &str = "neon-rail/interceptor/hit";
pub const INTERCEPTOR_DOWN: &str = "neon-rail/interceptor/down";
pub const INTERCEPTOR_GONE: &str = "neon-rail/interceptor/gone";
/// A bend ahead: a tone from its side.
pub const BEND_TONE: &str = "neon-rail/bend/tone";
/// The outside rail singing for as long as a bend lasts.
pub const BEND_RAIL: &str = "neon-rail/bend/rail";
pub const BEND_SLIDE: &str = "neon-rail/bend/slide";
pub const BEND_SCRAPE: &str = "neon-rail/bend/scrape";
pub const SHIFT: &str = "neon-rail/skimmer/shift";
pub const EDGE: &str = "neon-rail/skimmer/edge";
pub const BOOST: &str = "neon-rail/skimmer/boost";
pub const BOOST_READY: &str = "neon-rail/skimmer/boost_ready";
pub const RAILGUN: &str = "neon-rail/skimmer/railgun";
pub const NO_LOCK: &str = "neon-rail/skimmer/no_lock";
pub const SLOWDOWN: &str = "neon-rail/skimmer/slowdown";
pub const OVERRIDE: &str = "neon-rail/skimmer/override";
pub const DENIED: &str = "neon-rail/skimmer/denied";
pub const SHIELD: &str = "neon-rail/skimmer/shield";

// What happened as something arrived.
pub const CLEAN: &str = "neon-rail/outcome/clean";
pub const PASS: &str = "neon-rail/outcome/pass";
pub const IMPACT: &str = "neon-rail/outcome/impact";
pub const SMASH: &str = "neon-rail/outcome/smash";
pub const RAILGUN_HIT: &str = "neon-rail/outcome/railgun_hit";
pub const REPAIR_GET: &str = "neon-rail/outcome/repair";
pub const SALVAGE_GET: &str = "neon-rail/outcome/salvage";
pub const MISSED: &str = "neon-rail/outcome/missed";
pub const MULTIPLIER: &str = "neon-rail/outcome/multiplier";
pub const SECTOR_START: &str = "neon-rail/outcome/sector_start";
pub const SECTOR_CLEAR: &str = "neon-rail/outcome/sector_clear";
pub const CONVOY: &str = "neon-rail/outcome/convoy";

// Between runs.
pub const UNLOCK: &str = "neon-rail/ui/unlock";
pub const UPGRADE: &str = "neon-rail/ui/upgrade";
pub const CHALLENGE: &str = "neon-rail/ui/challenge";

// Music.
pub const MUSIC_TITLE: &str = "neon-rail/music/title";
pub const MUSIC_INTERMISSION: &str = "neon-rail/music/intermission";
pub const MUSIC_WORKSHOP: &str = "neon-rail/music/workshop";
pub const MUSIC_VICTORY: &str = "neon-rail/music/victory";
pub const MUSIC_FAILURE: &str = "neon-rail/music/failure";
/// The run's dynamic score (see `parlor_core::score`).
pub const SCORE: [parlor_core::Stem; 6] = parlor_core::score_stems!("neon-rail");
/// The Black Sky event's lead, in place of the score's own.
pub const SCORE_EVENT_LEAD: &str = "neon-rail/score/event";
/// The score for the monthly Black Sky event: the same, with its own lead.
pub const SCORE_EVENT: [parlor_core::Stem; 6] = {
    let mut stems = SCORE;
    stems[2].key = SCORE_EVENT_LEAD;
    stems
};

/// How the sound check plays a cue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Play {
    Once,
    /// A loop, heard for a few seconds.
    Loop,
    /// A loop, heard coming toward you down the center lane.
    Approach,
    /// A loop, heard coming from the left, then sweeping across all three
    /// lanes.
    Sweep,
    Music,
}

/// One row of the sound check.
pub struct Entry {
    pub name: &'static str,
    pub meaning: &'static str,
    pub key: &'static str,
    pub play: Play,
}

const fn e(name: &'static str, meaning: &'static str, key: &'static str, play: Play) -> Entry {
    Entry {
        name,
        meaning,
        key,
        play,
    }
}

/// Every cue, in the order the sound check lists them.
pub const SOUND_CHECK: &[Entry] = &[
    e("Lane shift", "The magnetic snap when your skimmer changes lanes.", SHIFT, Play::Once),
    e("Rail edge", "You are already in the outside lane and cannot shift further.", EDGE, Play::Once),
    e("Flow vehicle", "Baseline traffic. Be in its lane when it arrives for steady score and lower stress. Missing it raises stress.", FLOW, Play::Approach),
    e("Fast passer", "Fast traffic with a short warning. Be in its lane, or have a slowdown pulse running, or it clips the corridor.", FAST, Play::Approach),
    e("Heavy blocker", "A dense vehicle. Stay out of its lane, or boost into it to force it open. Meeting it unboosted jams the corridor.", HEAVY, Play::Approach),
    e("Priority vehicle", "Priority traffic. Be in its lane, or use priority override or a slowdown pulse. Delaying it sharply raises stress.", PRIORITY, Play::Approach),
    e("Unstable vehicle", "A damaged vehicle. Stay out of its lane, boost through it, or shoot it with the rail gun. Even dodged, it spreads a little stress.", UNSTABLE, Play::Approach),
    e("Debris", "Incoming debris. Shift away before impact, or boost through it.", DEBRIS, Play::Approach),
    e("Drone", "A hostile drone. Shift away, boost through it, or fire the rail gun.", DRONE, Play::Approach),
    e("Hunter drone", "A drone that follows your lane, then locks on just before it arrives. Shift out after its lock tone, boost through it, or fire the rail gun.", HUNTER, Play::Approach),
    e("Hunter shift", "A hunter drone moved one lane, toward you.", HUNTER_HOP, Play::Once),
    e("Lock tone", "A hunter drone locked on and stops following. Shift out now, or fire: a shot after the lock tone always hits.", HUNTER_LOCK, Play::Once),
    e("Hunter sidestep", "A hunter drone dodged your shot and moved one lane over. It keeps hunting.", HUNTER_DODGE, Play::Once),
    e("Crossing traffic", "Traffic sweeping across all three lanes, one after another. Be out of each lane as it passes, or step in behind it. A slowdown pulse lets it clear the rail.", CROSSING, Play::Sweep),
    e("Interceptor behind", "Security's chase craft, behind you in a lane. It follows your shifts a beat late.", INTERCEPTOR_BEHIND, Play::Loop),
    e("Interceptor lock", "The Interceptor locks on your lane. Shift out before the beeps end.", INTERCEPTOR_LOCK, Play::Once),
    e("Interceptor surge", "The Interceptor surges to ram you. Shift out of its lane and it shoots past.", INTERCEPTOR_RAM, Play::Once),
    e("Interceptor ahead", "The Interceptor is ahead of you. Fire now: the rail gun always locks on it.", INTERCEPTOR_AHEAD, Play::Loop),
    e("Interceptor armor hit", "Your shot hit the Interceptor. It drops back behind you.", INTERCEPTOR_HIT, Play::Once),
    e("Interceptor down", "The Interceptor is destroyed.", INTERCEPTOR_DOWN, Play::Once),
    e("Interceptor gone", "The sector ended and the Interceptor broke off.", INTERCEPTOR_GONE, Play::Once),
    e("Bend ahead", "The rail bends soon, toward the side this tone comes from. Move to the inside lane, or boost at the bend's middle.", BEND_TONE, Play::Once),
    e("Outside rail", "You are in a bend. The rail sings on the outside, the side you slide toward.", BEND_RAIL, Play::Loop),
    e("Bend slide", "Halfway round the bend, your skimmer slid one lane outward.", BEND_SLIDE, Play::Once),
    e("Wall scrape", "You were in the outside lane at the bend's middle and scraped the wall. It counts as a hit.", BEND_SCRAPE, Play::Once),
    e("Full blockade", "A barrier across all three lanes. Boost on the bright chime to breach it.", BLOCKADE, Play::Loop),
    e("Boost chime", "Boost now: a blockade arrives in under a second.", BOOST_CHIME, Play::Once),
    e("Repair pickup", "Restores hull when you are in its lane as it arrives.", REPAIR, Play::Approach),
    e("Salvage", "Score and debrief credits when you are in its lane as it arrives.", SALVAGE, Play::Approach),
    e("Ghost car", "From 17 October to the day after Halloween, a flow vehicle in costume: its pulse with a hollow whistle. Meet it as usual.", GHOST_FLOW, Play::Approach),
    e("Cargo crate", "In the Friday night run, salvage as a cargo crate: its pulse with a bright chime. Be in its lane for double salvage points.", CARGO_CRATE, Play::Approach),
    e("Priority notice", "Plays with every priority vehicle as it is announced.", PRIORITY_NOTICE, Play::Once),
    e("Stress warning", "Network pressure is climbing. Also plays with heavy blockers and unstable vehicles as they are announced.", STRESS_WARNING, Play::Once),
    e("Overload danger", "High stress. The corridor is close to collapse. Repeats while stress stays high.", OVERLOAD, Play::Once),
    e("Recovery window", "Stress is falling out of danger.", RECOVERY, Play::Once),
    e("Clean pass", "You met traffic in its lane: threaded, cleared or held.", CLEAN, Play::Once),
    e("Dodge", "A hazard went by in another lane.", PASS, Play::Once),
    e("Impact", "Something hit the skimmer. Hull lost and the multiplier resets.", IMPACT, Play::Once),
    e("Boost smash", "You boosted through something: debris, a drone, a blocker or a blockade.", SMASH, Play::Once),
    e("Flow lane missed", "A flow vehicle went by without you. Stress rises.", MISSED, Play::Once),
    e("Repair secured", "Hull restored.", REPAIR_GET, Play::Once),
    e("Salvage secured", "Salvage collected.", SALVAGE_GET, Play::Once),
    e("Boost", "Boost engaged, for just under a second.", BOOST, Play::Once),
    e("Boost ready", "Your boost has recharged.", BOOST_READY, Play::Once),
    e("Rail gun", "The rail gun fires at the nearest drone or unstable vehicle in the last second of its approach.", RAILGUN, Play::Once),
    e("Rail gun hit", "The rail gun destroyed its target.", RAILGUN_HIT, Play::Once),
    e("No lock", "The rail gun found nothing in range to shoot. Fire again as the target closes in.", NO_LOCK, Play::Once),
    e("Slowdown pulse", "Emergency slowdown: fast passers, priority traffic and heavy blockers are eased for a few seconds.", SLOWDOWN, Play::Once),
    e("Priority override", "Priority traffic is held for you for a few seconds, whatever lane you are in.", OVERRIDE, Play::Once),
    e("Not ready", "A tool is recharging or out of charges.", DENIED, Play::Once),
    e("Shield", "Shield plating absorbed a hit.", SHIELD, Play::Once),
    e("Strained engine", "Your hull is under a third. The engine rattles until you repair it.", RATTLE, Play::Loop),
    e("Multiplier up", "Four clean plays in a row raised the score multiplier.", MULTIPLIER, Play::Once),
    e("Sector start", "A new sector begins.", SECTOR_START, Play::Once),
    e("Sector clear", "Sector clear bonus: stress eases and the multiplier rises.", SECTOR_CLEAR, Play::Once),
    e("Evacuation train through", "In the monthly Black Sky event, an evacuation train cleared: triple priority points.", CONVOY, Play::Once),
];

/// The controller rumble that goes with a cue, if any.
pub fn felt(key: &str) -> Option<hearken::rumble::Effect> {
    Some(match key {
        IMPACT => hearken::rumble::Effect::thump(0.7),
        SMASH => hearken::rumble::Effect::thump(1.0),
        RAILGUN_HIT => hearken::rumble::Effect::bump(0.5),
        REPAIR_GET => hearken::rumble::Effect::bump(0.3),
        SALVAGE_GET => hearken::rumble::Effect::tap(),
        OVERLOAD => hearken::rumble::Effect::blip(),
        STRESS_WARNING => hearken::rumble::Effect::blip(),
        PRIORITY_NOTICE => hearken::rumble::Effect::blip(),
        SECTOR_CLEAR => hearken::rumble::Effect::celebrate(800),
        SECTOR_START => hearken::rumble::Effect::bump(0.4),
        BOOST => hearken::rumble::Effect::sweep_right(),
        BOOST_READY => hearken::rumble::Effect::tap(),
        SHIELD => hearken::rumble::Effect::bump(0.4),
        SHIFT => hearken::rumble::Effect::tap(),
        EDGE => hearken::rumble::Effect::bump(0.3),
        RAILGUN => hearken::rumble::Effect::bump(0.4),
        NO_LOCK => hearken::rumble::Effect::tap(),
        DENIED => hearken::rumble::Effect::tap(),
        SLOWDOWN => hearken::rumble::Effect::bump(0.3),
        OVERRIDE => hearken::rumble::Effect::sweep_left(),
        CLEAN => hearken::rumble::Effect::tap(),
        PASS => hearken::rumble::Effect::tap(),
        MISSED => hearken::rumble::Effect::bump(0.3),
        MULTIPLIER => hearken::rumble::Effect::tap(),
        CONVOY => hearken::rumble::Effect::sweep_left(),
        RECOVERY => hearken::rumble::Effect::tap(),
        _ => return None,
    })
}
