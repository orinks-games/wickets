//! Achievements and Apple Game Center integration.
//!
//! All 18 Wicket's achievements are tracked locally from [`Records`] on every
//! platform and browsable from [`AchievementsScreen`]. On iPhone and iPad,
//! `ctx.game_center` also syncs those achievements and 5 leaderboards with
//! Apple Game Center and opens the native dashboard.

use std::collections::{BTreeMap, BTreeSet};

use hearken::game_center::{
    AchievementProgress, AuthState, DashboardPage, GameCenterConfig, GameCenterEvent,
};
use hearken::menu::{Menu, MenuCore, MenuItem};
use hearken::{Ctx, UiSound};
use serde_json::Value;

use crate::{Date, Pace, Parlor, Period, Records, ScoreResult};

/// Achievement identifiers configured in App Store Connect for `net.orinks.wickets`.
pub mod achievements {
    /// Play your first game in Wicket's.
    pub const FIRST_GAME: &str = "net.orinks.wickets.ach.first_game";
    /// Play 5 different games.
    pub const PARLOR_REGULAR: &str = "net.orinks.wickets.ach.parlor_regular";
    /// Play 10 different games.
    pub const PARLOR_EXPLORER: &str = "net.orinks.wickets.ach.parlor_explorer";
    /// Play 20 different games.
    pub const PARLOR_VETERAN: &str = "net.orinks.wickets.ach.parlor_veteran";
    /// Finish a game's tutorial.
    pub const FIRST_LESSON: &str = "net.orinks.wickets.ach.first_lesson";
    /// Finish 5 game tutorials.
    pub const QUICK_STUDY: &str = "net.orinks.wickets.ach.quick_study";
    /// Finish any daily, weekly or monthly challenge.
    pub const FIRST_CHALLENGE: &str = "net.orinks.wickets.ach.first_challenge";
    /// Finish a daily challenge.
    pub const DAILY_CHALLENGER: &str = "net.orinks.wickets.ach.daily_challenger";
    /// Finish a weekly challenge.
    pub const WEEKLY_CHALLENGER: &str = "net.orinks.wickets.ach.weekly_challenger";
    /// Finish a monthly challenge.
    pub const MONTHLY_CHALLENGER: &str = "net.orinks.wickets.ach.monthly_challenger";
    /// Finish challenges 3 days in a row.
    pub const STREAK_3: &str = "net.orinks.wickets.ach.streak_3";
    /// Finish challenges 7 days in a row.
    pub const STREAK_7: &str = "net.orinks.wickets.ach.streak_7";
    /// Finish challenges 30 days in a row.
    pub const STREAK_30: &str = "net.orinks.wickets.ach.streak_30";
    /// Finish 25 challenges in total.
    pub const CHALLENGES_25: &str = "net.orinks.wickets.ach.challenges_25";
    /// Earn your first unlockable.
    pub const FIRST_UNLOCK: &str = "net.orinks.wickets.ach.first_unlock";
    /// Earn 10 unlockables across all games.
    pub const COLLECTOR_10: &str = "net.orinks.wickets.ach.collector_10";
    /// Earn 25 unlockables across all games.
    pub const COLLECTOR_25: &str = "net.orinks.wickets.ach.collector_25";
    /// Beat your own high score in any game.
    pub const NEW_BEST: &str = "net.orinks.wickets.ach.new_best";
}

/// Leaderboard identifiers configured in App Store Connect for `net.orinks.wickets`.
pub mod leaderboards {
    /// Longest daily parlor challenge streak, in days.
    pub const CHALLENGE_STREAK: &str = "net.orinks.wickets.lb.challenge_streak";
    /// Total daily, weekly and monthly challenge runs finished.
    pub const CHALLENGES_COMPLETED: &str = "net.orinks.wickets.lb.challenges_completed";
    /// Distinct games played in Wicket's.
    pub const GAMES_PLAYED: &str = "net.orinks.wickets.lb.games_played";
    /// Total unlockables earned across all games.
    pub const UNLOCKS_EARNED: &str = "net.orinks.wickets.lb.unlocks_earned";
    /// Highest single challenge score at normal or quick pace.
    pub const BEST_CHALLENGE_SCORE: &str = "net.orinks.wickets.lb.best_challenge_score";
}

/// Lobby menu row label for the in-game achievements screen on all platforms.
pub const ACHIEVEMENTS_ROW_LABEL: &str = "Achievements";

/// Lobby menu row help text for the in-game achievements screen.
pub const ACHIEVEMENTS_ROW_HELP: &str = "Check your achievements and progress.";

/// `State::name` for [`AchievementsScreen`].
pub const ACHIEVEMENTS_SCREEN_NAME: &str = "parlor_achievements";

/// Static definition of one Wicket's achievement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AchievementDef {
    pub id: &'static str,
    pub name: &'static str,
    pub rule: &'static str,
    pub target: u32,
}

/// Live progress for one achievement, computed from saved [`Records`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AchievementStatus {
    pub def: AchievementDef,
    pub current: u32,
    pub earned: bool,
}

impl AchievementStatus {
    /// Row label shown in [`AchievementsScreen`].
    pub fn row_label(&self) -> String {
        if self.earned {
            format!("{}, earned", self.def.name)
        } else if self.def.target > 1 {
            format!("{}, {} of {}", self.def.name, self.current, self.def.target)
        } else {
            format!("{}, locked", self.def.name)
        }
    }

    /// Spoken summary when the player activates the achievement row.
    pub fn detail_line(&self) -> String {
        if self.earned {
            format!("{}. Earned. {}", self.def.name, self.def.rule)
        } else if self.def.target > 1 {
            format!(
                "{}. {} of {}. {}",
                self.def.name, self.current, self.def.target, self.def.rule
            )
        } else {
            format!("{}. Locked. {}", self.def.name, self.def.rule)
        }
    }
}

/// The 18 Wicket's achievements, shared between the in-game screen and iOS
/// Game Center.
pub const ACHIEVEMENTS: &[AchievementDef] = &[
    AchievementDef {
        id: achievements::FIRST_GAME,
        name: "First Game",
        rule: "Play your first game in Wicket's.",
        target: 1,
    },
    AchievementDef {
        id: achievements::PARLOR_REGULAR,
        name: "Parlor Regular",
        rule: "Play 5 different games.",
        target: 5,
    },
    AchievementDef {
        id: achievements::PARLOR_EXPLORER,
        name: "Parlor Explorer",
        rule: "Play 10 different games.",
        target: 10,
    },
    AchievementDef {
        id: achievements::PARLOR_VETERAN,
        name: "Parlor Veteran",
        rule: "Play 20 different games.",
        target: 20,
    },
    AchievementDef {
        id: achievements::FIRST_LESSON,
        name: "First Lesson",
        rule: "Finish a game's tutorial.",
        target: 1,
    },
    AchievementDef {
        id: achievements::QUICK_STUDY,
        name: "Quick Study",
        rule: "Finish 5 game tutorials.",
        target: 5,
    },
    AchievementDef {
        id: achievements::FIRST_CHALLENGE,
        name: "First Challenge",
        rule: "Finish any daily, weekly, or monthly challenge.",
        target: 1,
    },
    AchievementDef {
        id: achievements::DAILY_CHALLENGER,
        name: "Daily Challenger",
        rule: "Finish a daily challenge.",
        target: 1,
    },
    AchievementDef {
        id: achievements::WEEKLY_CHALLENGER,
        name: "Weekly Challenger",
        rule: "Finish a weekly challenge.",
        target: 1,
    },
    AchievementDef {
        id: achievements::MONTHLY_CHALLENGER,
        name: "Monthly Challenger",
        rule: "Finish a monthly challenge.",
        target: 1,
    },
    AchievementDef {
        id: achievements::STREAK_3,
        name: "3-Day Streak",
        rule: "Finish challenges 3 days in a row.",
        target: 3,
    },
    AchievementDef {
        id: achievements::STREAK_7,
        name: "7-Day Streak",
        rule: "Finish challenges 7 days in a row.",
        target: 7,
    },
    AchievementDef {
        id: achievements::STREAK_30,
        name: "30-Day Streak",
        rule: "Finish challenges 30 days in a row.",
        target: 30,
    },
    AchievementDef {
        id: achievements::CHALLENGES_25,
        name: "25 Challenges",
        rule: "Finish 25 challenges in total.",
        target: 25,
    },
    AchievementDef {
        id: achievements::FIRST_UNLOCK,
        name: "First Unlock",
        rule: "Earn your first unlockable.",
        target: 1,
    },
    AchievementDef {
        id: achievements::COLLECTOR_10,
        name: "Collector",
        rule: "Earn 10 unlockables across all games.",
        target: 10,
    },
    AchievementDef {
        id: achievements::COLLECTOR_25,
        name: "Grand Collector",
        rule: "Earn 25 unlockables across all games.",
        target: 25,
    },
    AchievementDef {
        id: achievements::NEW_BEST,
        name: "New Best",
        rule: "Beat your own high score in any game.",
        target: 1,
    },
];

/// Returns live status for all 18 achievements from saved [`Records`].
pub fn achievements_status(ctx: &mut Ctx<Parlor>) -> Vec<AchievementStatus> {
    let stats = snapshot(ctx);
    evaluate_achievements(&stats)
}

/// Returns `(earned, total)` achievement counts from saved [`Records`].
pub fn earned_count(ctx: &mut Ctx<Parlor>) -> (usize, usize) {
    let list = achievements_status(ctx);
    let earned = list.iter().filter(|a| a.earned).count();
    (earned, list.len())
}

fn evaluate_achievements(stats: &ProgressionSnapshot) -> Vec<AchievementStatus> {
    ACHIEVEMENTS
        .iter()
        .copied()
        .map(|def| {
            let raw = match def.id {
                achievements::FIRST_GAME
                | achievements::PARLOR_REGULAR
                | achievements::PARLOR_EXPLORER
                | achievements::PARLOR_VETERAN => stats.games_played,
                achievements::FIRST_LESSON | achievements::QUICK_STUDY => stats.tutorials_done,
                achievements::FIRST_CHALLENGE | achievements::CHALLENGES_25 => {
                    stats.challenges_completed
                }
                achievements::DAILY_CHALLENGER => u32::from(stats.daily_done),
                achievements::WEEKLY_CHALLENGER => u32::from(stats.weekly_done),
                achievements::MONTHLY_CHALLENGER => u32::from(stats.monthly_done),
                achievements::STREAK_3 | achievements::STREAK_7 | achievements::STREAK_30 => {
                    stats.best_challenge_streak
                }
                achievements::FIRST_UNLOCK
                | achievements::COLLECTOR_10
                | achievements::COLLECTOR_25 => stats.unlocks_earned,
                achievements::NEW_BEST => u32::from(stats.has_new_best),
                _ => 0,
            };
            let current = raw.min(def.target);
            AchievementStatus {
                def,
                current,
                earned: current >= def.target,
            }
        })
        .collect()
}

/// In-game screen listing all 18 Wicket's achievements with earned state and
/// progress.
pub struct AchievementsScreen {
    menu: MenuCore<Self, Parlor>,
}

impl AchievementsScreen {
    pub fn new() -> Self {
        AchievementsScreen {
            menu: MenuCore::new(ACHIEVEMENTS_ROW_LABEL).with_intro_help(
                "Up and Down move through the list, Enter reads the chosen achievement, \
                 F1 reads how to earn it, Escape goes back.",
            ),
        }
    }
}

impl Default for AchievementsScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl Menu for AchievementsScreen {
    type Game = Parlor;

    fn name(&self) -> &'static str {
        ACHIEVEMENTS_SCREEN_NAME
    }

    fn menu(&self) -> &MenuCore<Self, Parlor> {
        &self.menu
    }

    fn menu_mut(&mut self) -> &mut MenuCore<Self, Parlor> {
        &mut self.menu
    }

    fn build_items(&mut self, ctx: &mut Ctx<Parlor>) -> Vec<MenuItem<Self, Parlor>> {
        let list = achievements_status(ctx);
        let earned = list.iter().filter(|a| a.earned).count();
        let total = list.len();
        let summary = format!("{earned} of {total} earned");
        let summary_say = format!("{earned} of {total} achievements earned.");

        let mut items = Vec::with_capacity(list.len() + 2);
        items.push(
            MenuItem::new(summary, move |_s: &mut Self, ctx: &mut Ctx<Parlor>| {
                ctx.say(&summary_say);
            })
            .help("Your total achievements earned in Wicket's."),
        );
        for item in list {
            let label = item.row_label();
            let detail = item.detail_line();
            items.push(
                MenuItem::new(label, move |_s: &mut Self, ctx: &mut Ctx<Parlor>| {
                    ctx.say(&detail);
                })
                .help(item.def.rule),
            );
        }
        items.push(
            MenuItem::new("Back", |_s: &mut Self, ctx: &mut Ctx<Parlor>| {
                ctx.play_ui(UiSound::Back);
                ctx.pop()
            })
            .help("Return to the lobby."),
        );
        items
    }
}

/// Lobby menu row label on iOS.
pub const ROW_LABEL: &str = "Game Center";

/// Lobby menu row help text on iOS.
pub const ROW_HELP: &str = "Open your Game Center achievements and leaderboards.";

/// Spoken when opening the native Game Center dashboard.
pub const OPENING_DASHBOARD: &str = "Opening Game Center.";

/// Spoken when Game Center sign-in is still in progress or retried.
pub const SIGNING_IN: &str = "Signing in to Game Center.";

/// Default Game Center configuration for Wicket's: authenticate at launch and
/// leave the floating Access Point hidden so it stays out of direct-touch areas.
pub fn config() -> GameCenterConfig {
    GameCenterConfig::new()
}

/// Drains Game Center events each frame and backfills local progress once
/// sign-in completes.
pub fn pump(ctx: &mut Ctx<Parlor>) {
    if !ctx.game_center.is_available() {
        return;
    }
    let events = ctx.game_center.take_events();
    for event in events {
        if matches!(event, GameCenterEvent::Authenticated(_)) {
            sync_all(ctx, false);
        }
    }
}

/// Opens the native Game Center dashboard, or starts sign-in if the player is
/// not signed in yet.
pub fn open_dashboard(ctx: &mut Ctx<Parlor>) {
    match ctx.game_center.auth_state() {
        AuthState::Authenticated(_) => {
            ctx.say(OPENING_DASHBOARD);
            ctx.game_center.show_dashboard(DashboardPage::Default);
        }
        AuthState::Authenticating => {
            ctx.say(SIGNING_IN);
        }
        AuthState::Unauthenticated | AuthState::Failed(_) => {
            ctx.say(SIGNING_IN);
            ctx.game_center.authenticate();
        }
        AuthState::Unavailable => {}
    }
}

/// Reports game-played progression after a game is marked played.
pub fn on_game_played(ctx: &mut Ctx<Parlor>, game: &str) {
    if !ctx.game_center.is_available() || is_ignored_game(game) {
        return;
    }
    let stats = snapshot(ctx);
    let mut batch = Vec::new();
    push_milestone(
        &mut batch,
        achievements::FIRST_GAME,
        stats.games_played,
        1,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::PARLOR_REGULAR,
        stats.games_played,
        5,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::PARLOR_EXPLORER,
        stats.games_played,
        10,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::PARLOR_VETERAN,
        stats.games_played,
        20,
        true,
    );
    ctx.game_center.report_achievements(&batch);
    if stats.games_played > 0 {
        ctx.game_center
            .submit_score(leaderboards::GAMES_PLAYED, stats.games_played as i64);
    }
}

/// Reports tutorial progression after a game's tutorial finishes.
pub fn on_tutorial_done(ctx: &mut Ctx<Parlor>, game: &str) {
    if !ctx.game_center.is_available() || is_ignored_game(game) {
        return;
    }
    let stats = snapshot(ctx);
    let mut batch = Vec::new();
    push_milestone(
        &mut batch,
        achievements::FIRST_LESSON,
        stats.tutorials_done,
        1,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::QUICK_STUDY,
        stats.tutorials_done,
        5,
        true,
    );
    ctx.game_center.report_achievements(&batch);
}

/// Reports challenge achievements and leaderboards after a challenge run is
/// submitted.
pub fn on_challenge_submitted(
    ctx: &mut Ctx<Parlor>,
    game: &str,
    period: Period,
    pace: Pace,
    score: u64,
    result: ScoreResult,
) {
    if is_ignored_game(game) {
        return;
    }
    if matches!(result, ScoreResult::NewBest { .. }) {
        record_new_best(ctx);
    }
    if !ctx.game_center.is_available() {
        return;
    }
    let stats = snapshot(ctx);
    let mut batch = Vec::new();
    push_milestone(
        &mut batch,
        achievements::FIRST_CHALLENGE,
        stats.challenges_completed,
        1,
        true,
    );
    match period {
        Period::Daily => batch.push(AchievementProgress::new(
            achievements::DAILY_CHALLENGER,
            100.0,
            true,
        )),
        Period::Weekly => batch.push(AchievementProgress::new(
            achievements::WEEKLY_CHALLENGER,
            100.0,
            true,
        )),
        Period::Monthly => batch.push(AchievementProgress::new(
            achievements::MONTHLY_CHALLENGER,
            100.0,
            true,
        )),
    }
    push_milestone(
        &mut batch,
        achievements::STREAK_3,
        stats.best_challenge_streak,
        3,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::STREAK_7,
        stats.best_challenge_streak,
        7,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::STREAK_30,
        stats.best_challenge_streak,
        30,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::CHALLENGES_25,
        stats.challenges_completed,
        25,
        true,
    );
    ctx.game_center.report_achievements(&batch);

    if stats.best_challenge_streak > 0 {
        ctx.game_center.submit_score(
            leaderboards::CHALLENGE_STREAK,
            stats.best_challenge_streak as i64,
        );
    }
    if stats.challenges_completed > 0 {
        ctx.game_center.submit_score(
            leaderboards::CHALLENGES_COMPLETED,
            stats.challenges_completed as i64,
        );
    }
    if pace != Pace::Relaxed {
        let best = stats
            .best_challenge_score
            .map_or(score, |b| b.max(score))
            .min(i64::MAX as u64) as i64;
        ctx.game_center
            .submit_score(leaderboards::BEST_CHALLENGE_SCORE, best);
    }
}

/// Reports unlockable achievements and leaderboard count after earning an unlock.
pub fn on_unlock_earned(ctx: &mut Ctx<Parlor>, game: &str) {
    if !ctx.game_center.is_available() || is_ignored_game(game) {
        return;
    }
    let stats = snapshot(ctx);
    let mut batch = Vec::new();
    push_milestone(
        &mut batch,
        achievements::FIRST_UNLOCK,
        stats.unlocks_earned,
        1,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::COLLECTOR_10,
        stats.unlocks_earned,
        10,
        true,
    );
    push_milestone(
        &mut batch,
        achievements::COLLECTOR_25,
        stats.unlocks_earned,
        25,
        true,
    );
    ctx.game_center.report_achievements(&batch);
    if stats.unlocks_earned > 0 {
        ctx.game_center
            .submit_score(leaderboards::UNLOCKS_EARNED, stats.unlocks_earned as i64);
    }
}

/// Reports the personal-best achievement when a player beats a previous score
/// on a score board (ignoring cumulative progress counters such as days or
/// nights).
pub fn on_score_recorded(ctx: &mut Ctx<Parlor>, game: &str, board: &str, result: ScoreResult) {
    if is_ignored_game(game) || is_progress_board(board) {
        return;
    }
    if is_real_new_best(result) {
        record_new_best(ctx);
    }
}

const NEW_BEST_KEY: &str = "parlor/new_best";

fn is_real_new_best(result: ScoreResult) -> bool {
    matches!(result, ScoreResult::NewBest { previous } if previous > 0)
}

fn record_new_best(ctx: &mut Ctx<Parlor>) {
    Records::store(ctx, NEW_BEST_KEY, &true);
    if ctx.game_center.is_available() {
        ctx.game_center.unlock_achievement(achievements::NEW_BEST);
    }
}

/// Syncs all locally saved progression to Game Center. Used with
/// `show_banners = false` on sign-in to backfill offline or pre-update progress.
pub fn sync_all(ctx: &mut Ctx<Parlor>, show_banners: bool) {
    if !ctx.game_center.is_available() {
        return;
    }
    let stats = snapshot(ctx);
    let mut batch = Vec::new();

    push_milestone(
        &mut batch,
        achievements::FIRST_GAME,
        stats.games_played,
        1,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::PARLOR_REGULAR,
        stats.games_played,
        5,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::PARLOR_EXPLORER,
        stats.games_played,
        10,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::PARLOR_VETERAN,
        stats.games_played,
        20,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::FIRST_LESSON,
        stats.tutorials_done,
        1,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::QUICK_STUDY,
        stats.tutorials_done,
        5,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::FIRST_CHALLENGE,
        stats.challenges_completed,
        1,
        show_banners,
    );
    if stats.daily_done {
        batch.push(AchievementProgress::new(
            achievements::DAILY_CHALLENGER,
            100.0,
            show_banners,
        ));
    }
    if stats.weekly_done {
        batch.push(AchievementProgress::new(
            achievements::WEEKLY_CHALLENGER,
            100.0,
            show_banners,
        ));
    }
    if stats.monthly_done {
        batch.push(AchievementProgress::new(
            achievements::MONTHLY_CHALLENGER,
            100.0,
            show_banners,
        ));
    }
    push_milestone(
        &mut batch,
        achievements::STREAK_3,
        stats.best_challenge_streak,
        3,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::STREAK_7,
        stats.best_challenge_streak,
        7,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::STREAK_30,
        stats.best_challenge_streak,
        30,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::CHALLENGES_25,
        stats.challenges_completed,
        25,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::FIRST_UNLOCK,
        stats.unlocks_earned,
        1,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::COLLECTOR_10,
        stats.unlocks_earned,
        10,
        show_banners,
    );
    push_milestone(
        &mut batch,
        achievements::COLLECTOR_25,
        stats.unlocks_earned,
        25,
        show_banners,
    );
    if stats.has_new_best {
        batch.push(AchievementProgress::new(
            achievements::NEW_BEST,
            100.0,
            show_banners,
        ));
    }

    ctx.game_center.report_achievements(&batch);

    if stats.best_challenge_streak > 0 {
        ctx.game_center.submit_score(
            leaderboards::CHALLENGE_STREAK,
            stats.best_challenge_streak as i64,
        );
    }
    if stats.challenges_completed > 0 {
        ctx.game_center.submit_score(
            leaderboards::CHALLENGES_COMPLETED,
            stats.challenges_completed as i64,
        );
    }
    if stats.games_played > 0 {
        ctx.game_center
            .submit_score(leaderboards::GAMES_PLAYED, stats.games_played as i64);
    }
    if stats.unlocks_earned > 0 {
        ctx.game_center
            .submit_score(leaderboards::UNLOCKS_EARNED, stats.unlocks_earned as i64);
    }
    if let Some(best_score) = stats.best_challenge_score {
        let best = best_score.min(i64::MAX as u64) as i64;
        ctx.game_center
            .submit_score(leaderboards::BEST_CHALLENGE_SCORE, best);
    }
}

fn is_ignored_game(game: &str) -> bool {
    let root = game.split('/').next().unwrap_or(game);
    root.is_empty() || root == "dummy"
}

/// Boards used to track cumulative or campaign progress rather than a single
/// run's high score.
fn is_progress_board(board: &str) -> bool {
    matches!(
        board,
        "days" | "nights" | "varieties" | "harvests" | "furthest" | "training"
    )
}

fn push_milestone(
    batch: &mut Vec<AchievementProgress>,
    id: &'static str,
    current: u32,
    target: u32,
    show_banner_on_complete: bool,
) {
    if current == 0 || target == 0 {
        return;
    }
    let percent = ((current.min(target) as f64) / (target as f64)) * 100.0;
    let show_banner = show_banner_on_complete && current >= target;
    batch.push(AchievementProgress::new(id, percent, show_banner));
}

#[derive(Default, Debug, PartialEq, Eq)]
struct ProgressionSnapshot {
    games_played: u32,
    tutorials_done: u32,
    unlocks_earned: u32,
    challenges_completed: u32,
    best_challenge_streak: u32,
    daily_done: bool,
    weekly_done: bool,
    monthly_done: bool,
    best_challenge_score: Option<u64>,
    has_new_best: bool,
}

fn snapshot(ctx: &mut Ctx<Parlor>) -> ProgressionSnapshot {
    Records::with_entries(ctx, summarize_entries)
}

fn summarize_entries(entries: &BTreeMap<String, Value>) -> ProgressionSnapshot {
    let mut stats = ProgressionSnapshot::default();
    let mut played_games: BTreeSet<&str> = BTreeSet::new();
    for (key, value) in entries {
        if key.starts_with("dummy/") {
            continue;
        }
        if key == NEW_BEST_KEY {
            if value.as_bool() == Some(true) {
                stats.has_new_best = true;
            }
            continue;
        }
        if key == "parlor/days" {
            if let Some(map) = value.as_object() {
                let mut dates: Vec<i64> = Vec::new();
                for (day, count) in map {
                    let n = count.as_u64().unwrap_or(0);
                    if n > 0 {
                        stats.challenges_completed = stats
                            .challenges_completed
                            .saturating_add(n.min(u32::MAX as u64) as u32);
                        if let Some(d) = Date::parse(day) {
                            dates.push(d.days());
                        }
                    }
                }
                stats.best_challenge_streak = longest_consecutive_days(&mut dates);
            }
            continue;
        }
        if let Some(game) = key.strip_suffix("/played") {
            if value.as_bool() == Some(true) && !is_ignored_game(game) {
                played_games.insert(game.split('/').next().unwrap_or(game));
            }
            continue;
        }
        if let Some(game) = key.strip_suffix("/scores") {
            if value.as_object().is_some_and(|m| !m.is_empty()) && !is_ignored_game(game) {
                played_games.insert(game.split('/').next().unwrap_or(game));
            }
            continue;
        }
        if key.ends_with("/tutorial_read") {
            if value.as_bool() == Some(true) {
                stats.tutorials_done = stats.tutorials_done.saturating_add(1);
            }
            continue;
        }
        if key.ends_with("/unlocks") {
            if let Some(earned) = value.get("earned").and_then(Value::as_array) {
                stats.unlocks_earned = stats
                    .unlocks_earned
                    .saturating_add(earned.len().min(u32::MAX as usize) as u32);
            }
            continue;
        }
        if let Some(game) = key.strip_suffix("/challenges") {
            if let Some(map) = value.as_object() {
                if !map.is_empty() && !is_ignored_game(game) {
                    played_games.insert(game.split('/').next().unwrap_or(game));
                }
                for (slot, score) in map {
                    if slot.starts_with("daily:") {
                        stats.daily_done = true;
                    } else if slot.starts_with("weekly:") {
                        stats.weekly_done = true;
                    } else if slot.starts_with("monthly:") {
                        stats.monthly_done = true;
                    }
                    if !slot.ends_with("-relaxed") {
                        if let Some(s) = score.as_u64() {
                            stats.best_challenge_score =
                                Some(stats.best_challenge_score.map_or(s, |b| b.max(s)));
                        }
                    }
                }
            }
        }
    }
    stats.games_played = played_games.len().min(u32::MAX as usize) as u32;
    stats
}

fn longest_consecutive_days(days: &mut [i64]) -> u32 {
    if days.is_empty() {
        return 0;
    }
    days.sort_unstable();
    let mut best = 1u32;
    let mut run = 1u32;
    for pair in days.windows(2) {
        if pair[1] == pair[0] {
            continue;
        }
        if pair[1] == pair[0] + 1 {
            run = run.saturating_add(1);
            best = best.max(run);
        } else {
            run = 1;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use hearken::game_center::{FakeBackend, GameCenter, PlayerInfo};
    use hearken::Headless;

    use super::*;
    use crate::menus::testing::Base;
    use crate::{Challenge, Challenges, Unlock, Unlocks};

    fn sample_player() -> PlayerInfo {
        PlayerInfo {
            game_player_id: "G:1".into(),
            team_player_id: "T:1".into(),
            display_name: "Orinks".into(),
            alias: "Orinks".into(),
            is_underage: false,
        }
    }

    fn with_fake_gc() -> (Headless<Parlor>, FakeBackend) {
        let mut h = Headless::new(Default::default(), Base);
        let fake = FakeBackend::new();
        h.app.ctx.game_center = GameCenter::with_backend(Box::new(fake.clone()));
        (h, fake)
    }

    fn sign_in(h: &mut Headless<Parlor>, fake: &FakeBackend) {
        h.app.ctx.game_center.authenticate();
        fake.push_event(GameCenterEvent::Authenticated(sample_player()));
        h.app.ctx.game_center.tick();
        pump(&mut h.app.ctx);
    }

    #[test]
    fn longest_streak_handles_gaps_and_duplicates() {
        assert_eq!(longest_consecutive_days(&mut []), 0);
        assert_eq!(longest_consecutive_days(&mut [10]), 1);
        assert_eq!(longest_consecutive_days(&mut [12, 10, 11, 11, 15, 16]), 3);
    }

    #[test]
    fn games_played_tutorials_scores_and_unlocks_report_progress() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();
        sign_in(&mut h, &fake);

        crate::tutorial::mark_played(&mut h.app.ctx, "belfry");
        crate::tutorial::mark_tutorial_done(&mut h.app.ctx, "belfry");
        Records::record(&mut h.app.ctx, "belfry", "best", 100);
        Records::record(&mut h.app.ctx, "belfry", "best", 250);
        Unlocks::earn(&mut h.app.ctx, "belfry", "bell-1");

        // Dummy test games are ignored.
        crate::tutorial::mark_played(&mut h.app.ctx, "dummy");
        Records::record(&mut h.app.ctx, "dummy", "best", 500);
        Records::record(&mut h.app.ctx, "dummy", "best", 900);

        let guard = state.lock().unwrap();
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::FIRST_GAME && a.completed && a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::PARLOR_REGULAR
                && (a.percent_complete - 20.0).abs() < 1e-6
                && !a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::FIRST_LESSON && a.completed && a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::NEW_BEST && a.completed && a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::FIRST_UNLOCK && a.completed && a.show_banner));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::GAMES_PLAYED && s.score == 1));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::UNLOCKS_EARNED && s.score == 1));
    }

    #[test]
    fn challenges_report_streaks_and_filter_relaxed_scores() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();
        sign_in(&mut h, &fake);

        for (day, pace, score) in [
            (14, Pace::Normal, 1200),
            (15, Pace::Relaxed, 9999),
            (16, Pace::Quick, 1800),
        ] {
            h.app.ctx.game.today = Some(Date::new(2026, 10, day));
            let c = Challenge::current(&h.app.ctx, "tightrope", Period::Daily);
            Challenges::submit_at(&mut h.app.ctx, &c, pace, score);
        }

        let guard = state.lock().unwrap();
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::DAILY_CHALLENGER && a.completed));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::STREAK_3 && a.completed && a.show_banner));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::CHALLENGE_STREAK && s.score == 3));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::CHALLENGES_COMPLETED && s.score == 3));
        // Relaxed score (9999) is excluded; best normal/quick score is 1800.
        assert!(!guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::BEST_CHALLENGE_SCORE && s.score == 9999));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::BEST_CHALLENGE_SCORE && s.score == 1800));
    }

    #[test]
    fn sign_in_silently_backfills_existing_progress() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();

        // Progress earned before sign-in (with dormant/unauthenticated bridge).
        h.app.ctx.game.today = Some(Date::new(2026, 10, 16));
        crate::tutorial::mark_played(&mut h.app.ctx, "belfry");
        let list = vec![Unlock::new("u1", "Group", "One", "Rule.", "About.")];
        Unlocks::earn_all(&mut h.app.ctx, "belfry", &list, &["u1"]);
        let c = Challenge::current(&h.app.ctx, "belfry", Period::Weekly);
        Challenges::submit(&mut h.app.ctx, &c, 450);

        // Nothing sent while unauthenticated.
        assert!(state.lock().unwrap().reported_achievements.is_empty());
        assert!(state.lock().unwrap().submitted_scores.is_empty());

        // Sign-in completes -> pump backfills silently (show_banner = false).
        sign_in(&mut h, &fake);

        let guard = state.lock().unwrap();
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::FIRST_GAME && a.completed && !a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::WEEKLY_CHALLENGER && a.completed && !a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::FIRST_UNLOCK && a.completed && !a.show_banner));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::BEST_CHALLENGE_SCORE && s.score == 450));
    }

    #[test]
    fn open_dashboard_authenticates_then_opens() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();

        open_dashboard(&mut h.app.ctx);
        assert_eq!(state.lock().unwrap().auth_calls, 1);
        assert!(state.lock().unwrap().shown_dashboards.is_empty());

        fake.push_event(GameCenterEvent::Authenticated(sample_player()));
        h.app.ctx.game_center.tick();
        pump(&mut h.app.ctx);

        open_dashboard(&mut h.app.ctx);
        assert_eq!(
            state.lock().unwrap().shown_dashboards,
            vec![DashboardPage::Default]
        );
    }

    #[test]
    fn signed_out_new_best_and_challenge_new_best_sync_and_counters_do_not() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();

        // Progress counter boards must not unlock NEW_BEST.
        Records::record(&mut h.app.ctx, "rooftop-garden", "days", 1);
        Records::record(&mut h.app.ctx, "rooftop-garden", "days", 2);
        Records::record(&mut h.app.ctx, "lantern-lake", "nights", 1);
        Records::record(&mut h.app.ctx, "lantern-lake", "nights", 2);
        sign_in(&mut h, &fake);
        assert!(!state
            .lock()
            .unwrap()
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::NEW_BEST));

        // Challenge NewBest unlocks NEW_BEST.
        h.app.ctx.game.today = Some(Date::new(2026, 4, 10));
        let c = Challenge::current(&h.app.ctx, "belfry", Period::Daily);
        Challenges::submit(&mut h.app.ctx, &c, 100);
        assert!(!state
            .lock()
            .unwrap()
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::NEW_BEST));
        Challenges::submit(&mut h.app.ctx, &c, 250);
        assert!(state
            .lock()
            .unwrap()
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::NEW_BEST && a.completed));

        // Signed-out NewBest persists and backfills on later sign-in.
        let (mut h2, fake2) = with_fake_gc();
        let state2 = fake2.state();
        Records::record(&mut h2.app.ctx, "belfry", "best", 100);
        Records::record(&mut h2.app.ctx, "belfry", "best", 200);
        assert!(state2.lock().unwrap().reported_achievements.is_empty());
        sign_in(&mut h2, &fake2);
        assert!(state2
            .lock()
            .unwrap()
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::NEW_BEST && a.completed && !a.show_banner));

        // Beating a saved zero challenge score unlocks NEW_BEST.
        let mut h3 = Headless::new(Default::default(), Base);
        h3.app.ctx.game.today = Some(Date::new(2026, 4, 11));
        let c3 = Challenge::current(&h3.app.ctx, "belfry", Period::Daily);
        Challenges::submit(&mut h3.app.ctx, &c3, 0);
        assert!(!achievements_status(&mut h3.app.ctx)
            .iter()
            .find(|a| a.def.id == achievements::NEW_BEST)
            .unwrap()
            .earned);
        Challenges::submit(&mut h3.app.ctx, &c3, 50);
        assert!(achievements_status(&mut h3.app.ctx)
            .iter()
            .find(|a| a.def.id == achievements::NEW_BEST)
            .unwrap()
            .earned);
    }

    #[test]
    fn zero_score_challenge_ranks_and_legacy_saves_count_played_games() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();

        // Legacy save with scores and challenges but no `<game>/played` flag.
        let mut legacy_scores = BTreeMap::new();
        legacy_scores.insert("best".to_string(), 50u64);
        Records::store(&mut h.app.ctx, "belfry/scores", &legacy_scores);
        let mut legacy_challenges = BTreeMap::new();
        legacy_challenges.insert("daily:2026-04-01".to_string(), 0u64);
        Records::store(&mut h.app.ctx, "larkfield/challenges", &legacy_challenges);

        sign_in(&mut h, &fake);
        let guard = state.lock().unwrap();
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::GAMES_PLAYED && s.score == 2));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::BEST_CHALLENGE_SCORE && s.score == 0));
    }

    #[test]
    fn desktop_achievements_track_all_18_and_persist_new_best_without_game_center() {
        let mut h = Headless::new(Default::default(), Base);
        assert!(!h.app.ctx.game_center.is_available());
        assert_eq!(ACHIEVEMENTS.len(), 18);
        assert_eq!(earned_count(&mut h.app.ctx), (0, 18));

        // Play a game, finish a tutorial, earn an unlock, beat a high score,
        // and finish a daily challenge — all on desktop (no Game Center).
        crate::tutorial::note_played(&mut h.app.ctx, "belfry");
        crate::tutorial::mark_tutorial_done(&mut h.app.ctx, "belfry");
        Unlocks::earn(&mut h.app.ctx, "belfry", "u1");
        Records::record(&mut h.app.ctx, "belfry", "best", 100);
        Records::record(&mut h.app.ctx, "belfry", "best", 250);
        h.app.ctx.game.today = Some(Date::new(2026, 4, 15));
        let c = Challenge::current(&h.app.ctx, "belfry", Period::Daily);
        Challenges::submit(&mut h.app.ctx, &c, 300);

        let statuses = achievements_status(&mut h.app.ctx);
        assert_eq!(statuses.len(), 18);
        let by_id = |id: &str| statuses.iter().find(|s| s.def.id == id).unwrap();

        assert!(by_id(achievements::FIRST_GAME).earned);
        assert_eq!(by_id(achievements::PARLOR_REGULAR).current, 1);
        assert!(!by_id(achievements::PARLOR_REGULAR).earned);
        assert!(by_id(achievements::FIRST_LESSON).earned);
        assert!(by_id(achievements::FIRST_UNLOCK).earned);
        assert!(by_id(achievements::FIRST_CHALLENGE).earned);
        assert!(by_id(achievements::DAILY_CHALLENGER).earned);
        assert!(by_id(achievements::NEW_BEST).earned);
        assert!(!by_id(achievements::WEEKLY_CHALLENGER).earned);
        assert_eq!(earned_count(&mut h.app.ctx), (6, 18));
    }

    #[test]
    fn achievements_screen_lists_summary_all_18_and_back() {
        let mut h = Headless::new(Default::default(), AchievementsScreen::new());
        crate::tutorial::note_played(&mut h.app.ctx, "belfry");
        h.app.ctx.replace(AchievementsScreen::new());
        h.frame(0.0);

        let items: Vec<String> = h
            .app
            .top_lines()
            .into_iter()
            .skip(1)
            .map(|l| l.trim_start_matches(['>', ' ']).to_string())
            .collect();
        assert_eq!(items.len(), 20);
        assert_eq!(items[0], "1 of 18 earned");
        assert_eq!(items[1], "First Game, earned");
        assert_eq!(items[2], "Parlor Regular, 1 of 5");
        assert_eq!(items[19], "Back");
    }
}
