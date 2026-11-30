//! Gift Sort's screen: the briefing, the belt, and where a run goes when
//! it ends.

use hearken::text::sentence_start;
use hearken::{Bus, Ctx, InputEvent, Sound, State};
use parlor_core::score::{DANGER, HURRY};
use parlor_core::{Mood, Pages, Parlor, ParlorAction, Rng, RunClock, Score};

use crate::challenge::{self, Part};
use crate::gifts::{SendRefusal, Shift, ShiftState, SortEvent, Spot, SHIFTS};
use crate::mode::{story_bridge, Mode};
use crate::progress::{self, Progress};
use crate::sound::{self, cue, cue_at, stinger};
use crate::{fresh_rng, pause, results, ID};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// The wishes are read; the belt waits for the player.
    Briefing,
    Playing,
}

/// What the workshop's score hears: it builds as the shift's quota fills,
/// the streak grows and the shifts go on. The shift's last ten seconds
/// hurry it, and a gift near the edge darkens it.
pub fn mood(shift: &Shift) -> Mood {
    if shift.state != ShiftState::Running {
        return Mood::new(0.0);
    }
    let quota = shift.sorted as f32 / shift.spec.quota.max(1) as f32;
    let streak = shift.streak.min(5) as f32 / 5.0;
    let night = (shift.spec.level - 1) as f32 / (SHIFTS - 1) as f32;
    Mood::new(0.2 + 0.45 * quota + 0.2 * streak + 0.15 * night)
        .with_flag(HURRY, shift.clock <= 10.0)
        .with_flag(DANGER, shift.gift.as_ref().is_some_and(|g| g.warned))
}

/// One Gift Sort run: shift after shift until the last or the clock wins.
pub struct SortRun {
    mode: Mode,
    /// The shift the run started from, for Play again.
    first: u32,
    level: u32,
    last: u32,
    shift: Shift,
    /// Points from shifts already cleared.
    banked: u64,
    phase: Phase,
    belt: Sound,
    rng: Rng,
    told_arrive: bool,
    told_warn: bool,
    /// The shift's first low-clock warning has been spoken.
    told_low: bool,
    bonus: u64,
    sorted: u32,
    broken: u32,
    wrongs: u32,
    /// "It sounds like a rattle." waits for the shake to finish.
    pending: Option<(f64, String)>,
    /// The workshop's music, while the belt runs.
    pub score: Score,
    /// S, in layers: a second press reads the rest.
    status_key: parlor_core::StatusKey,
    /// Run inside the tutorial: no "to go" count, since the lesson moves
    /// on before the quota, and the step prompts say when a gift lands.
    pub lesson: bool,
    /// The run's game clock: its pace, fixed when the run starts, and the
    /// hold that keeps the belt and the shift clock still while a line is
    /// spoken. In the lesson it also keeps the belt from starting until
    /// the step's prompt has been said.
    pub clock: RunClock,
    /// In the lesson, the start key was pressed while the wishes were
    /// still being said: the belt starts once they have been.
    start_waiting: bool,
    /// Game time held for speech while this shift's belt ran: it comes
    /// off the time left for the clock bonus, so a hold never raises it.
    shift_held: f64,
}

/// "1 second", "5 seconds" or "5.5 seconds".
fn secs(s: f64) -> String {
    if (s - s.round()).abs() < 0.05 {
        let n = s.round();
        let unit = if n == 1.0 { "second" } else { "seconds" };
        format!("{n:.0} {unit}")
    } else {
        format!("{s:.1} seconds")
    }
}

impl SortRun {
    /// A run in `mode`; `start` is the first shift for a free run.
    pub fn new(mode: Mode, start: u32) -> SortRun {
        let (first, last) = mode.shifts(start.clamp(1, SHIFTS));
        let mut rng = match mode.plan() {
            Some(plan) => Rng::seeded(plan.run_seed),
            None => fresh_rng(),
        };
        let shift = Self::make_shift(&mode, first, Rng::seeded(rng.next_u64()));
        SortRun {
            status_key: Default::default(),
            mode,
            first,
            level: first,
            last,
            shift,
            banked: 0,
            phase: Phase::Briefing,
            belt: Sound::NONE,
            rng,
            told_arrive: false,
            told_warn: false,
            told_low: false,
            bonus: 0,
            sorted: 0,
            broken: 0,
            wrongs: 0,
            pending: None,
            score: Score::new(),
            lesson: false,
            clock: RunClock::default(),
            start_waiting: false,
            shift_held: 0.0,
        }
    }

    /// A lesson step's prompt is being said: it gets a full hold of its
    /// own, and the gift on the belt rides its whole way after it.
    pub fn lesson_prompt(&mut self) {
        self.clock.reset();
        if self.lesson {
            self.told_arrive = true;
            // The gift on the belt rides its whole way after the prompt.
            if let Some(g) = self.shift.gift.as_mut() {
                g.ridden = 0.0;
                g.warned = false;
            }
        }
    }

    /// Shift `level`, with the challenge's twist when there is one.
    fn make_shift(mode: &Mode, level: u32, rng: Rng) -> Shift {
        match mode.plan() {
            Some(plan) => plan.shift(level, rng),
            None => Shift::new(level, rng),
        }
    }

    /// "Shift 3".
    fn shift_name(&self) -> String {
        let shift = self.shift.spec.level;
        format!("Shift {shift}")
    }

    /// The shift on the belt, for the tutorial and tests.
    pub fn shift(&self) -> &Shift {
        &self.shift
    }

    /// Whether the belt is running, the briefing over.
    pub fn playing(&self) -> bool {
        self.phase == Phase::Playing
    }

    /// The run's score so far.
    pub fn score(&self) -> u64 {
        self.banked + self.shift.score
    }

    fn name(ctx: &Ctx<Parlor>, action: ParlorAction) -> String {
        ctx.control_name(action)
    }

    /// One recipient's wish, as a sentence.
    fn wish_line(&self, i: usize) -> String {
        self.wish_sentence(i, false)
    }

    /// One recipient's wish as a whole sentence; `now` after a change of
    /// mind.
    fn wish_sentence(&self, i: usize, now: bool) -> String {
        let r = &self.shift.recipients[i];
        let (who, gift) = (r.name, r.item);
        let sound = self.shift.spec.say_sounds.then(|| r.wish.with_article());
        match (r.spot, sound, now) {
            (Spot::Left, None, false) => format!("{who}, on your left, wishes for {gift}."),
            (Spot::Left, Some(sound), false) => {
                format!("{who}, on your left, wishes for {gift}, {sound} in the box.")
            }
            (Spot::Left, None, true) => format!("{who}, on your left, now wishes for {gift}."),
            (Spot::Left, Some(sound), true) => {
                format!("{who}, on your left, now wishes for {gift}, {sound} in the box.")
            }
            (Spot::Right, None, false) => format!("{who}, on your right, wishes for {gift}."),
            (Spot::Right, Some(sound), false) => {
                format!("{who}, on your right, wishes for {gift}, {sound} in the box.")
            }
            (Spot::Right, None, true) => format!("{who}, on your right, now wishes for {gift}."),
            (Spot::Right, Some(sound), true) => {
                format!("{who}, on your right, now wishes for {gift}, {sound} in the box.")
            }
            (_, None, false) => format!("{who}, straight ahead, wishes for {gift}."),
            (_, Some(sound), false) => {
                format!("{who}, straight ahead, wishes for {gift}, {sound} in the box.")
            }
            (_, None, true) => format!("{who}, straight ahead, now wishes for {gift}."),
            (_, Some(sound), true) => {
                format!("{who}, straight ahead, now wishes for {gift}, {sound} in the box.")
            }
        }
    }

    /// Every wish on this shift, as R says them.
    pub fn wishes(&self, ctx: &Ctx<Parlor>) -> String {
        let mut parts: Vec<String> = (0..self.shift.recipients.len())
            .map(|i| self.wish_line(i))
            .collect();
        if self.shift.spec.sack {
            let sack_keys = Self::name(ctx, ParlorAction::Down);
            parts.push(format!(
                "Gifts nobody wished for go in the return sack behind you, with {sack_keys}."
            ));
        }
        parts.join(" ")
    }

    fn briefing(&self, ctx: &Ctx<Parlor>) -> String {
        let spec = &self.shift.spec;
        let primary = Self::name(ctx, ParlorAction::Primary);
        let (level, last, quota) = (spec.level, self.last, spec.quota);
        let time = secs(spec.time.round());
        let wishes = self.wishes(ctx);
        let mut text = if self.last > self.level || self.mode.is_story() {
            format!("Shift {level} of {last}. Sort {quota} gifts in {time}. {wishes}")
        } else {
            format!("Shift {level}. Sort {quota} gifts in {time}. {wishes}")
        };
        if spec.level == 1 {
            let shake_keys = &primary;
            let left_keys = Self::name(ctx, ParlorAction::Left);
            let right_keys = Self::name(ctx, ParlorAction::Right);
            text.push(' ');
            text.push_str(&format!("Shake each gift with {shake_keys}."));
            text.push(' ');
            text.push_str(&format!(
                "Then send it with {left_keys} or {right_keys} to the person who wished for it, before it rides off the end of the belt."
            ));
            text.push_str(" A wrong guess costs time, but the gift stays on the belt.");
        } else if spec.level == 2 {
            let ahead_keys = sentence_start(&Self::name(ctx, ParlorAction::Up));
            text.push(' ');
            text.push_str(&format!("{ahead_keys} sends a gift straight ahead."));
        }
        if spec.level == 4 {
            text.push_str(" From now on, the wishes do not say what they sound like. Think about what each one would sound like in a box.");
        }
        if spec.mind_change {
            text.push_str(" Someone may change their mind half way through.");
        }
        if let Some(plan) = self.mode.plan() {
            if plan.twists_gifts() {
                text.push(' ');
                text.push_str(&plan.twist_line());
            }
        }
        let start_keys = sentence_start(&primary);
        text.push(' ');
        text.push_str(&format!("{start_keys} starts the belt."));
        text
    }

    /// The status key, in layers. First: the gift on the belt and the
    /// clock. A second press: the shift, gifts sorted and the score.
    fn status(&self, ctx: &Ctx<Parlor>) -> Vec<String> {
        let s = &self.shift;
        let gift = match (&s.gift, self.phase) {
            (_, Phase::Briefing) => "The belt has not started.".to_string(),
            (None, _) => "Belt empty. A gift is coming.".to_string(),
            (Some(g), _) => {
                let time = secs(g.left().ceil());
                if g.shakes == 0 {
                    format!("A gift is on the belt, not shaken yet, {time} from the edge.")
                } else {
                    format!("A gift is on the belt, shaken, {time} from the edge.")
                }
            }
        };
        let _ = ctx;
        let clock = secs(s.clock.ceil());
        let (shift_name, sorted, quota, score) =
            (self.shift_name(), s.sorted, s.spec.quota, self.score());
        vec![
            format!("{gift} {clock} on the clock."),
            format!("{shift_name}. {sorted} of {quota} sorted. Score {score}."),
        ]
    }

    fn start_belt(&mut self, ctx: &mut Ctx<Parlor>) {
        self.phase = Phase::Playing;
        self.belt = ctx.audio.start_loop(sound::BELT, None, Bus::AMBIENCE);
        ctx.audio
            .set_pitch(self.belt, 1.0 + 0.05 * (self.level - 1) as f32);
        let mood = mood(&self.shift);
        self.score.start(ctx, &sound::SCORE, mood);
        // The briefing's hold is over: the belt's first lines get one of
        // their own.
        self.clock.reset();
        if !self.lesson {
            // The lesson's next step says the belt is running.
            ctx.say("The belt starts rolling.");
        }
    }

    fn stop_belt(&mut self, ctx: &mut Ctx<Parlor>) {
        ctx.audio.stop(self.belt, 300);
        self.belt = Sound::NONE;
        self.score.stop(ctx);
    }

    fn who(&self, spot: Spot) -> &'static str {
        self.shift.at(spot).map(|r| r.name).unwrap_or("Nobody")
    }

    fn voice(&mut self, ctx: &mut Ctx<Parlor>, event: SortEvent) {
        match event {
            SortEvent::Arrived => {
                ctx.audio
                    .play_at(sound::ARRIVE, sound::GIFT_POS, Bus::EFFECTS);
                if !self.told_arrive {
                    self.told_arrive = true;
                    // A line to act on: a full hold of its own.
                    self.clock.reset();
                    let primary = Self::name(ctx, ParlorAction::Primary);
                    ctx.say_queued(format!("A gift on the belt. Shake it with {primary}."));
                }
            }
            SortEvent::Warn => {
                cue(ctx, sound::WARN);
                if !self.told_warn {
                    self.told_warn = true;
                    self.clock.reset();
                    ctx.say("Near the edge.");
                }
            }
            SortEvent::Fell { penalty, .. } => {
                self.pending = None;
                cue(ctx, sound::FALL);
                ctx.rumble(hearken::rumble::Effect::thump(0.5));
                ctx.say(format!("Crash. Minus {}.", secs(penalty)));
            }
            SortEvent::Correct { spot, points, .. } => {
                self.pending = None;
                let to_go = self.shift.spec.quota.saturating_sub(self.shift.sorted);
                let more = to_go > 0 && !self.lesson;
                if spot == Spot::Sack {
                    cue_at(ctx, sound::SACK, spot);
                    ctx.say(if more {
                        format!("Into the return sack. Plus {points}. {to_go} to go.")
                    } else {
                        format!("Into the return sack. Plus {points}.")
                    });
                } else {
                    cue_at(ctx, sound::SEND, spot);
                    cue_at(ctx, sound::CORRECT, spot);
                    ctx.rumble(hearken::rumble::Effect::tap());
                    let who = self.who(spot);
                    ctx.say(if more {
                        format!("{who} is delighted. Plus {points}. {to_go} to go.")
                    } else {
                        format!("{who} is delighted. Plus {points}.")
                    });
                }
            }
            SortEvent::Wrong { spot, penalty } => {
                cue_at(ctx, sound::WRONG, spot);
                ctx.rumble(hearken::rumble::Effect::bump(0.4));
                let penalty = secs(penalty);
                ctx.say(if spot == Spot::Sack {
                    format!("Someone wished for that. Minus {penalty}.")
                } else {
                    let who = self.who(spot);
                    format!("{who} didn't wish for that. Minus {penalty}.")
                });
            }
            SortEvent::ClockLow(n) => {
                cue(ctx, sound::CLOCK);
                if !self.told_low {
                    self.told_low = true;
                    if n == 1 {
                        ctx.say_queued("1 second left!");
                    } else {
                        ctx.say_queued(format!("{n} seconds left!"));
                    }
                }
            }
            SortEvent::MindChanged { who } => {
                cue(ctx, sound::CHANGE);
                // The player must act on this line: a full hold for it,
                // however long the lines before it ran.
                self.clock.reset();
                // Queued, so a delivery line said in the same frame is
                // heard first, and neither is lost.
                let wish = self.wish_sentence(who, true);
                ctx.say_queued(format!("Change of plans. {wish}"));
            }
            SortEvent::Cleared { bonus } => {
                // The bonus for the time left, less the time held for
                // speech, never below zero.
                let held = std::mem::take(&mut self.shift_held);
                let level = self.shift.spec.level as u64;
                let left = (self.shift.clock - held).max(0.0);
                let fair = ((left.floor() as u64) * 10 * level + 250 * level).min(bonus);
                self.shift.score -= bonus - fair;
                self.bonus = fair;
            }
            SortEvent::TimeUp => {}
        }
    }

    fn after(&mut self, ctx: &mut Ctx<Parlor>, events: Vec<SortEvent>) {
        for e in events {
            self.voice(ctx, e);
        }
        match self.shift.state {
            ShiftState::Running => {}
            ShiftState::Cleared => self.cleared(ctx),
            ShiftState::Failed => self.finish(ctx, false),
        }
    }

    fn tally(&mut self) {
        self.sorted += self.shift.sorted;
        self.broken += self.shift.broken;
        self.wrongs += self.shift.wrongs;
    }

    fn cleared(&mut self, ctx: &mut Ctx<Parlor>) {
        self.stop_belt(ctx);
        self.pending = None;
        cue(ctx, sound::CLEAR);
        self.banked += self.shift.score;
        self.tally();
        if self.mode.plan().is_none() {
            Progress::open_shift(ctx, self.level + 1);
        }
        if self.level >= self.last {
            self.finish(ctx, true);
            return;
        }
        let done = self.level;
        self.level += 1;
        self.shift = Self::make_shift(&self.mode, self.level, Rng::seeded(self.rng.next_u64()));
        self.phase = Phase::Briefing;
        self.start_waiting = false;
        self.shift_held = 0.0;
        self.told_low = false;
        let (bonus, score) = (self.bonus, self.score());
        ctx.say_queued(format!(
            "Shift {done} complete. {bonus} bonus points for the time left. Score {score}."
        ));
        let brief = self.briefing(ctx);
        ctx.say_queued(brief);
    }

    fn summary(&self) -> String {
        let (sorted, broken, wrongs) = (self.sorted, self.broken, self.wrongs);
        let gifts = if sorted == 1 {
            "1 gift delivered".to_string()
        } else {
            format!("{sorted} gifts delivered")
        };
        let broken = format!("{broken} broken");
        let guesses = if wrongs == 1 {
            "1 wrong guess".to_string()
        } else {
            format!("{wrongs} wrong guesses")
        };
        format!("{gifts}, {broken}, {guesses}.")
    }

    fn finish(&mut self, ctx: &mut Ctx<Parlor>, success: bool) {
        self.stop_belt(ctx);
        self.pending = None;
        if !success {
            self.banked += self.shift.score;
            self.tally();
        }
        let score = self.banked;
        let level = self.level;
        let head = if success {
            stinger(ctx, sound::WIN);
            ctx.rumble(hearken::rumble::Effect::celebrate(1000));
            String::new()
        } else {
            stinger(ctx, sound::LOSE);
            format!("Time's up on shift {level}. ")
        };
        match self.mode.clone() {
            Mode::Story { blizzard, .. } if success => {
                let mut pages = vec![format!(
                    "The last shift is sorted. {} Gift Sort score {score}.",
                    self.summary()
                )];
                pages.extend(story_bridge(blizzard));
                let pace = self.clock.pace();
                ctx.replace(crate::desk_run::story_desk(blizzard, score, pages, pace));
            }
            Mode::Story { blizzard, .. } => {
                let board = if blizzard {
                    progress::BLIZZARD_BOARD
                } else {
                    progress::STORY_BOARD
                };
                let line = progress::record_at(ctx, board, self.clock.pace(), score);
                let pages = vec![format!(
                    "{head}The story ends on the workshop floor this year. {} Story score {score}. {line}",
                    self.summary()
                )];
                let summary = format!("Time's up on shift {level}. Story score {score}");
                results::show(
                    ctx,
                    pages.clone(),
                    results::story(blizzard, false, summary, pages),
                );
            }
            Mode::Challenge { plan, .. } if success && plan.part == Part::Double => {
                let pages = vec![
                    format!(
                        "The last shift is sorted. {} Gift Sort score {score}.",
                        self.summary()
                    ),
                    "Then a stack of letters at the Wish Desk. Your Gift Sort score comes with you.".to_string(),
                ];
                let pace = self.clock.pace();
                ctx.replace(Pages::new(pages).then(move |ctx| {
                    let mode = Mode::Challenge {
                        plan: plan.clone(),
                        gifts: score,
                    };
                    ctx.replace(crate::desk_run::DeskRun::new(mode, plan.stacks().0).at_pace(pace));
                }));
            }
            Mode::Challenge { plan, .. } => {
                let cleared = match (success, plan.part) {
                    (true, _) => "Challenge cleared. ",
                    (false, Part::Double) => "The holiday double ends on the workshop floor. ",
                    _ => "",
                };
                let line = challenge::result_line(ctx, &plan, self.clock.pace(), score);
                let pages = vec![format!("{head}{cleared}{} {line}", self.summary())];
                let summary = if success {
                    format!("Challenge cleared. Score {score}")
                } else {
                    format!("Time's up on shift {level}. Score {score}")
                };
                results::show(
                    ctx,
                    pages.clone(),
                    results::challenge(&plan, summary, pages),
                );
            }
            _ => {
                let line = progress::record_at(ctx, progress::GIFT_BOARD, self.clock.pace(), score);
                let mut text = if success {
                    Progress::mark(ctx, |p| &mut p.all_gifts);
                    "Every shift is sorted. ".to_string()
                } else {
                    head
                };
                let summary = self.summary();
                text.push_str(&format!("{summary} Final score {score}. {line}"));
                let open = Progress::load(ctx).shifts_open();
                if !success && open > 1 {
                    text.push_str(&format!(
                        " You can start from any shift up to {open} on the title."
                    ));
                }
                let summary = if success {
                    format!("Every shift sorted. Score {score}")
                } else {
                    format!("Time's up on shift {level}. Score {score}")
                };
                let pages = vec![text];
                results::show(
                    ctx,
                    pages.clone(),
                    results::gift_sort(self.first, success, summary, pages),
                );
            }
        }
    }

    fn shake(&mut self, ctx: &mut Ctx<Parlor>) {
        match self.shift.shake() {
            Some(kind) => {
                ctx.audio
                    .play_at(sound::gift(kind), sound::GIFT_POS, Bus::EFFECTS);
                if self.shift.spec.level <= 2 {
                    let sound = kind.with_article();
                    self.pending = Some((1.1, format!("It sounds like {sound}.")));
                }
            }
            None => {
                cue(ctx, sound::EMPTY);
                ctx.say("Belt empty. A gift is coming.");
            }
        }
    }

    fn send(&mut self, ctx: &mut Ctx<Parlor>, spot: Spot) {
        match self.shift.send(spot) {
            Ok(events) => self.after(ctx, events),
            Err(SendRefusal::NoGift) => {
                cue(ctx, sound::EMPTY);
                ctx.say("Nothing on the belt to send yet.");
            }
            Err(SendRefusal::NoOne) => {
                cue(ctx, sound::EMPTY);
                if spot == Spot::Sack {
                    ctx.say("No return sack this shift.");
                } else {
                    ctx.say(match spot {
                        Spot::Left => "Nobody is standing on your left.",
                        Spot::Right => "Nobody is standing on your right.",
                        _ => "Nobody is standing straight ahead.",
                    });
                }
            }
        }
    }

    fn hint(&mut self, ctx: &mut Ctx<Parlor>) {
        let Some(gift) = self.shift.gift.clone() else {
            ctx.say("No gift on the belt yet.");
            return;
        };
        if gift.shakes == 0 {
            let primary = Self::name(ctx, ParlorAction::Primary);
            ctx.say(format!("Shake it first with {primary}."));
            return;
        }
        self.shift.take_hint();
        cue(ctx, sound::HINT);
        let home = self.shift.home_of(gift.kind);
        let sound = gift.kind.with_article();
        let send_keys = Self::spot_key(ctx, home);
        let text = match self.shift.at(home) {
            Some(r) => {
                let (who, item) = (r.name, r.item);
                let send = match r.spot {
                    Spot::Left => {
                        format!("{who} wished for it: send it on your left with {send_keys}.")
                    }
                    Spot::Right => {
                        format!("{who} wished for it: send it on your right with {send_keys}.")
                    }
                    _ => format!("{who} wished for it: send it straight ahead with {send_keys}."),
                };
                format!("That was {sound}: {item}. {send}")
            }
            None => {
                format!("That was {sound}. Nobody wished for it: return sack, with {send_keys}.")
            }
        };
        ctx.say(format!("{text} Half points for this gift."));
    }

    fn spot_key(ctx: &Ctx<Parlor>, spot: Spot) -> String {
        Self::name(
            ctx,
            match spot {
                Spot::Left => ParlorAction::Left,
                Spot::Ahead => ParlorAction::Up,
                Spot::Right => ParlorAction::Right,
                Spot::Sack => ParlorAction::Down,
            },
        )
    }

    fn reminder(&self, ctx: &Ctx<Parlor>) -> String {
        match self.phase {
            Phase::Briefing => {
                let start_keys = sentence_start(&Self::name(ctx, ParlorAction::Primary));
                let repeat_keys = Self::name(ctx, ParlorAction::Repeat);
                format!("{start_keys} starts the belt, {repeat_keys} repeats the wishes.")
            }
            Phase::Playing => {
                let shake_keys = sentence_start(&Self::name(ctx, ParlorAction::Primary));
                let left_keys = sentence_start(&Self::name(ctx, ParlorAction::Left));
                let right_keys = Self::name(ctx, ParlorAction::Right);
                if self.shift.spec.recipients == 2 {
                    crate::touch::words(ctx, format!(
                        "{shake_keys} shakes the gift. {left_keys} and {right_keys} send it. F1 explains the keys."
                    ))
                } else {
                    let ahead_keys = Self::name(ctx, ParlorAction::Up);
                    crate::touch::words(ctx, format!(
                        "{shake_keys} shakes the gift. {left_keys}, {ahead_keys} and {right_keys} send it. F1 explains the keys."
                    ))
                }
            }
        }
    }
}

impl State<Parlor> for SortRun {
    fn touch_mode(&self) -> hearken::touch::TouchMode {
        hearken::touch::TouchMode::Play
    }

    fn visuals(&self, ctx: &Ctx<Parlor>) -> hearken::visuals::Scene {
        self.visual_scene(ctx)
    }

    fn name(&self) -> &'static str {
        "winter_wonderland_gift_sort"
    }

    fn enter(&mut self, ctx: &mut Ctx<Parlor>) {
        ctx.audio.play_music(None, false);
        ctx.audio.set_bed(Some(sound::FIRE));
        // The pace is fixed for the run, every shift of it: a change in
        // Settings applies from the next run.
        self.clock = RunClock::start(ctx, ID);
        let brief = self.briefing(ctx);
        ctx.say(brief);
    }

    fn exit(&mut self, ctx: &mut Ctx<Parlor>) {
        self.stop_belt(ctx);
        ctx.audio.set_bed(None);
    }

    fn resume(&mut self, ctx: &mut Ctx<Parlor>) {
        // A pause ends any hold, so the resume line gets a full one.
        self.clock.reset();
        match self.phase {
            Phase::Briefing => {
                let brief = self.briefing(ctx);
                ctx.say(brief);
            }
            Phase::Playing => {
                let status = self.status(ctx).remove(0);
                ctx.say(format!("Back on the belt. {status}"));
            }
        }
    }

    fn handle_input(&mut self, ctx: &mut Ctx<Parlor>, event: &InputEvent) {
        if event.is_repeat() {
            return;
        }
        let action = ctx.action_for(event);
        if action.is_none() {
            match event.pressed() {
                Some(hearken::Key::Escape) => {
                    pause(ctx, &self.mode);
                }
                Some(_) => {
                    self.clock.asked();
                    let r = self.reminder(ctx);
                    ctx.say(r);
                }
                None => {}
            }
            return;
        }
        let Some(action) = action else { return };
        self.clock.asked_by(Some(action));
        if action == ParlorAction::Secondary {
            // Secondary reads the wishes again, as Repeat does.
            self.clock.asked();
        }
        match (self.phase, action) {
            (_, ParlorAction::Status) => {
                let layers = self.status(ctx);
                self.status_key.speak(ctx, layers);
            }
            (Phase::Briefing, ParlorAction::Primary) if self.lesson && self.clock.held() => {
                // The lesson is still saying the wishes: a soft knock, and
                // nothing said over them. The press is kept, and the belt
                // starts once they have been said.
                cue(ctx, sound::EMPTY);
                self.start_waiting = true;
            }
            (Phase::Briefing, ParlorAction::Primary) => self.start_belt(ctx),
            (Phase::Briefing, ParlorAction::Repeat | ParlorAction::Secondary) => {
                let b = self.briefing(ctx);
                ctx.say(b);
            }
            (Phase::Briefing, ParlorAction::Hint) => {
                let primary = Self::name(ctx, ParlorAction::Primary);
                ctx.say(format!(
                    "Remember who wants what, and where they stand. Each wish would make its own sound in a box. Press {primary} when you are ready."
                ));
            }
            (Phase::Briefing, _) => {
                let r = self.reminder(ctx);
                ctx.say(r);
            }
            (Phase::Playing, ParlorAction::Primary) => self.shake(ctx),
            (Phase::Playing, ParlorAction::Left) => self.send(ctx, Spot::Left),
            (Phase::Playing, ParlorAction::Up) => self.send(ctx, Spot::Ahead),
            (Phase::Playing, ParlorAction::Right) => self.send(ctx, Spot::Right),
            (Phase::Playing, ParlorAction::Down) => self.send(ctx, Spot::Sack),
            (Phase::Playing, ParlorAction::Repeat | ParlorAction::Secondary) => {
                let w = self.wishes(ctx);
                ctx.say(w);
            }
            (Phase::Playing, ParlorAction::Hint) => self.hint(ctx),
        }
    }

    fn update(&mut self, ctx: &mut Ctx<Parlor>, dt: f64) {
        // The belt, the gift's ride and the shift clock run on game time:
        // they hold while a line is spoken and run at the run's pace. The
        // clock runs in the briefing too, so the lesson knows when its
        // prompt has been said.
        let game_dt = self.clock.game_dt(ctx, dt);
        let held = self.clock.take_held_time();
        if self.phase == Phase::Playing {
            self.shift_held += held;
        }
        if self.phase == Phase::Briefing && self.start_waiting && !self.clock.held() {
            self.start_waiting = false;
            self.start_belt(ctx);
            return;
        }
        if self.phase != Phase::Playing {
            return;
        }
        // The shake's line waits for the shake sound, in real time, and
        // then for any line still being spoken, such as a lesson prompt.
        // The music keeps real time.
        if let Some((left, text)) = self.pending.as_mut() {
            if !self.clock.held() {
                *left -= dt;
            }
            if *left <= 0.0 {
                let text = std::mem::take(text);
                self.pending = None;
                ctx.say(text);
            }
        }
        if self.lesson {
            // A lesson shift never runs out of time, so it never ends in
            // results or a saved score.
            self.shift.clock = self.shift.clock.max(self.shift.spec.time);
        }
        let events = self.shift.update(game_dt);
        let mood = mood(&self.shift);
        self.score.follow(ctx, mood, dt);
        self.after(ctx, events);
    }

    fn lines(&self, _ctx: &Ctx<Parlor>) -> Vec<String> {
        let s = &self.shift;
        let mut out = vec![format!(
            "Gift Sort, shift {} ({}), {} of {} sorted, clock {:.1}, score {}",
            s.spec.level,
            if self.phase == Phase::Briefing {
                "briefing"
            } else {
                "playing"
            },
            s.sorted,
            s.spec.quota,
            s.clock,
            self.score()
        )];
        for r in &s.recipients {
            out.push(format!(
                "{}: {} wants {} ({})",
                r.spot.label(),
                r.name,
                r.item,
                r.wish.name()
            ));
        }
        if s.spec.sack {
            out.push("Sack: anything nobody wished for".to_string());
        }
        out.push(match &s.gift {
            None => "Gift: none on the belt".to_string(),
            Some(g) if g.shakes == 0 => {
                format!("Gift: not shaken, {:.1} seconds to the edge", g.left())
            }
            Some(g) => format!(
                "Gift: sounds like {}, {:.1} seconds to the edge",
                g.kind.name(),
                g.left()
            ),
        });
        out
    }

    fn help(&self, ctx: &Ctx<Parlor>) -> String {
        let n = |a| ctx.control_name(a);
        match self.phase {
            Phase::Briefing => {
                let start_key = sentence_start(&n(ParlorAction::Primary));
                let repeat_key = sentence_start(&n(ParlorAction::Repeat));
                let status_key = n(ParlorAction::Status);
                crate::touch::words(ctx, format!(
                    "Gift Sort briefing. {start_key} starts the belt. {repeat_key} repeats the wishes, {status_key} speaks the shift, Escape pauses."
                ))
            }
            Phase::Playing => {
                let shake_keys = sentence_start(&n(ParlorAction::Primary));
                let left_keys = sentence_start(&n(ParlorAction::Left));
                let right_keys = n(ParlorAction::Right);
                let ahead_keys = n(ParlorAction::Up);
                let sack_keys = n(ParlorAction::Down);
                let three = self.shift.spec.recipients != 2;
                let send = match (three, self.shift.spec.sack) {
                    (false, false) => format!("{left_keys} sends it left, {right_keys} right."),
                    (true, false) => format!(
                        "{left_keys} sends it left, {ahead_keys} straight ahead, {right_keys} right."
                    ),
                    (false, true) => format!(
                        "{left_keys} sends it left, {right_keys} right, and {sack_keys} drops it in the return sack behind you."
                    ),
                    (true, true) => format!(
                        "{left_keys} sends it left, {ahead_keys} straight ahead, {right_keys} right, and {sack_keys} drops it in the return sack behind you."
                    ),
                };
                let repeat_keys = sentence_start(&n(ParlorAction::Repeat));
                let status_keys = sentence_start(&n(ParlorAction::Status));
                let hint_keys = sentence_start(&n(ParlorAction::Hint));
                crate::touch::words(ctx, format!(
                    "Gift Sort. {shake_keys} shakes the gift. {send} {repeat_keys} repeats the wishes, {status_keys} speaks the clock and score, {hint_keys} gives a hint at half points. Escape pauses."
                ))
            }
        }
    }

    /// F1 during play: a long explanation is read as pages, with the game
    /// held still until they close.
    fn help_pressed(&mut self, ctx: &mut Ctx<Parlor>) {
        let help = self.help(ctx);
        parlor_core::explain(ctx, help);
    }
}

#[cfg(test)]
mod tests {
    use super::secs;

    #[test]
    fn one_second_is_singular() {
        assert_eq!(secs(1.0), "1 second");
        assert_eq!(secs(0.0), "0 seconds");
        assert_eq!(secs(5.0), "5 seconds");
        assert_eq!(secs(5.5), "5.5 seconds");
        assert_eq!(secs(1.5), "1.5 seconds");
    }
}

mod visuals_sortrun;
