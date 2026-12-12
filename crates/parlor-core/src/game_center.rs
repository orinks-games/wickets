//! Achievements and Apple Game Center integration.
//!
//! All 40 Wicket's achievements (totalling 1,000 Game Center points) are
//! tracked locally from [`Records`] on every platform and browsable from
//! [`AchievementsScreen`]. On iPhone and iPad, `ctx.game_center` also syncs
//! those achievements and 5 leaderboards with Apple Game Center and opens the
//! native dashboard.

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
    // Parlor and challenges
    /// Play your first game in Wicket's.
    pub const OPEN_FOR_BUSINESS: &str = "net.orinks.wickets.ach.open_for_business";
    /// Play 10 different games in Wicket's.
    pub const PARLOR_CIRCUIT: &str = "net.orinks.wickets.ach.parlor_circuit";
    /// Play 25 different games in Wicket's.
    pub const FULL_HOUSE: &str = "net.orinks.wickets.ach.full_house";
    /// Finish a daily, a weekly, and a monthly challenge.
    pub const TRIPLE_CROWN: &str = "net.orinks.wickets.ach.triple_crown";
    /// Finish challenges 7 days in a row.
    pub const WEEK_AT_THE_BOARD: &str = "net.orinks.wickets.ach.week_at_the_board";
    /// Finish challenges 30 days in a row.
    pub const MONTH_AT_THE_BOARD: &str = "net.orinks.wickets.ach.month_at_the_board";
    /// Finish 25 challenges in total.
    pub const BOARD_REGULAR: &str = "net.orinks.wickets.ach.board_regular";
    /// Earn 5 unlockables across all games.
    pub const CURIO_CABINET: &str = "net.orinks.wickets.ach.curio_cabinet";
    /// Beat your own high score in any game.
    pub const RAISING_THE_BAR: &str = "net.orinks.wickets.ach.raising_the_bar";

    // Action, arcade, and tabletop games
    /// Crack all 10 safes in Safecracker.
    pub const CROWN_VAULT: &str = "net.orinks.wickets.ach.crown_vault";
    /// Cross all 10 rooftop wires in Tightrope.
    pub const SKYLINE_SPIRE: &str = "net.orinks.wickets.ach.skyline_spire";
    /// Land on all 3 survey moons in Soft Landing.
    pub const LUNAR_SURVEY: &str = "net.orinks.wickets.ach.lunar_survey";
    /// Reach dive 4 in Sonar Dive.
    pub const DEEP_WATER: &str = "net.orinks.wickets.ach.deep_water";
    /// Pass 25 trains across your shifts in Signal Box.
    pub const CLEAR_THE_LINE: &str = "net.orinks.wickets.ach.clear_the_line";
    /// Bowl 3 strikes in a row in Midnight Lanes.
    pub const TURKEY_LANE: &str = "net.orinks.wickets.ach.turkey_lane";
    /// Bowl a perfect 300 game in Midnight Lanes.
    pub const PERFECT_300: &str = "net.orinks.wickets.ach.perfect_300";
    /// Reach pantry 5 in Pantry Mouse.
    pub const MIDNIGHT_FORAGER: &str = "net.orinks.wickets.ach.midnight_forager";
    /// Finish 10 deliveries in Freewheel.
    pub const CITY_COURIER: &str = "net.orinks.wickets.ach.city_courier";
    /// Reach pilot rank 5 in Neon Rail.
    pub const BLACK_SKY_ACE: &str = "net.orinks.wickets.ach.black_sky_ace";
    /// Solve 5 peals in Belfry.
    pub const MASTER_RINGER: &str = "net.orinks.wickets.ach.master_ringer";
    /// Win 3 saloon nights in Riverboat Dice.
    pub const SALOON_SHARK: &str = "net.orinks.wickets.ach.saloon_shark";
    /// Win a deal of Fireside Patience.
    pub const CLEAN_SWEEP: &str = "net.orinks.wickets.ach.clean_sweep";
    /// Clear 10 floors of Nevermore Manor in Haunted Hallways.
    pub const INTO_THE_MANOR: &str = "net.orinks.wickets.ach.into_the_manor";
    /// Clear all 100 floors of Nevermore Manor in Haunted Hallways.
    pub const HEART_OF_THE_MANOR: &str = "net.orinks.wickets.ach.heart_of_the_manor";

    // Cozy and discovery games
    /// Find all 8 landmarks in Lantern Lake.
    pub const LAKE_CHART: &str = "net.orinks.wickets.ach.lake_chart";
    /// Stock 10 sea species in your Tide Pools aquarium.
    pub const LIVING_TANK: &str = "net.orinks.wickets.ach.living_tank";
    /// Reach a harmony of 5 blooming plants in Rooftop Garden.
    pub const ROOFTOP_CHORUS: &str = "net.orinks.wickets.ach.rooftop_chorus";
    /// Complete a full year in Larkfield.
    pub const FOUR_SEASONS: &str = "net.orinks.wickets.ach.four_seasons";
    /// Earn a star on all 4 streams in Little Rapids.
    pub const DOWN_THE_STREAM: &str = "net.orinks.wickets.ach.down_the_stream";
    /// Trace 8 constellations in Stargazer.
    pub const STAR_CHART: &str = "net.orinks.wickets.ach.star_chart";
    /// Buy 8 teas in Slow Kettle.
    pub const TEA_SHELF: &str = "net.orinks.wickets.ach.tea_shelf";
    /// Log 8 bird species in your Birdsong Trail guide.
    pub const DAWN_CHORUS: &str = "net.orinks.wickets.ach.dawn_chorus";
    /// Create all 6 named chords in Firefly Meadow.
    pub const MEADOW_CHORD: &str = "net.orinks.wickets.ach.meadow_chord";

    // Seasonal parlor games
    /// Clear all 20 shows in Liberty Lights.
    pub const GRAND_FINALE: &str = "net.orinks.wickets.ach.grand_finale";
    /// Earn a star on all 8 courses in Harvest Feast.
    pub const FULL_TABLE: &str = "net.orinks.wickets.ach.full_table";
    /// Finish Story mode in Winter Wonderland.
    pub const WORKSHOP_HERO: &str = "net.orinks.wickets.ach.workshop_hero";
    /// Clear all 8 meadow rounds in Basket Run.
    pub const FULL_BASKET: &str = "net.orinks.wickets.ach.full_basket";
    /// Clear all 6 rooftops in one run of Cupid's Quiver.
    pub const ROOFTOP_ARCHER: &str = "net.orinks.wickets.ach.rooftop_archer";
    /// Earn a star on all 12 tunes in Clover Jig.
    pub const VILLAGE_CEILI: &str = "net.orinks.wickets.ach.village_ceili";
    /// Earn a star on all 8 streets in Dragon Dance.
    pub const PARADE_LEADER: &str = "net.orinks.wickets.ach.parade_leader";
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
    pub points: u16,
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

/// The 40 Wicket's achievements (totalling 1,000 Game Center points), shared
/// between the in-game screen and iOS Game Center.
pub const ACHIEVEMENTS: &[AchievementDef] = &[
    // Parlor and challenges (215 points)
    AchievementDef {
        id: achievements::OPEN_FOR_BUSINESS,
        name: "Open for Business",
        rule: "Play your first game in Wicket's.",
        target: 1,
        points: 10,
    },
    AchievementDef {
        id: achievements::PARLOR_CIRCUIT,
        name: "Parlor Circuit",
        rule: "Play 10 different games in Wicket's.",
        target: 10,
        points: 20,
    },
    AchievementDef {
        id: achievements::FULL_HOUSE,
        name: "Full House",
        rule: "Play 25 different games in Wicket's.",
        target: 25,
        points: 40,
    },
    AchievementDef {
        id: achievements::TRIPLE_CROWN,
        name: "Triple Crown",
        rule: "Finish a daily, a weekly, and a monthly challenge.",
        target: 3,
        points: 25,
    },
    AchievementDef {
        id: achievements::WEEK_AT_THE_BOARD,
        name: "Week at the Board",
        rule: "Finish challenges 7 days in a row.",
        target: 7,
        points: 25,
    },
    AchievementDef {
        id: achievements::MONTH_AT_THE_BOARD,
        name: "Month at the Board",
        rule: "Finish challenges 30 days in a row.",
        target: 30,
        points: 40,
    },
    AchievementDef {
        id: achievements::BOARD_REGULAR,
        name: "Board Regular",
        rule: "Finish 25 challenges in total.",
        target: 25,
        points: 25,
    },
    AchievementDef {
        id: achievements::CURIO_CABINET,
        name: "Curio Cabinet",
        rule: "Earn 5 unlockables across all games.",
        target: 5,
        points: 15,
    },
    AchievementDef {
        id: achievements::RAISING_THE_BAR,
        name: "Raising the Bar",
        rule: "Beat your own high score in any game.",
        target: 1,
        points: 15,
    },
    // Action, arcade, and tabletop games (420 points)
    AchievementDef {
        id: achievements::CROWN_VAULT,
        name: "Crown Vault",
        rule: "Crack all 10 safes in Safecracker.",
        target: 10,
        points: 35,
    },
    AchievementDef {
        id: achievements::SKYLINE_SPIRE,
        name: "Skyline Spire",
        rule: "Cross all 10 rooftop wires in Tightrope.",
        target: 10,
        points: 35,
    },
    AchievementDef {
        id: achievements::LUNAR_SURVEY,
        name: "Lunar Survey",
        rule: "Land on all 3 survey moons in Soft Landing.",
        target: 3,
        points: 25,
    },
    AchievementDef {
        id: achievements::DEEP_WATER,
        name: "Deep Water",
        rule: "Reach dive 4 in Sonar Dive.",
        target: 4,
        points: 25,
    },
    AchievementDef {
        id: achievements::CLEAR_THE_LINE,
        name: "Clear the Line",
        rule: "Pass 25 trains across your shifts in Signal Box.",
        target: 25,
        points: 25,
    },
    AchievementDef {
        id: achievements::TURKEY_LANE,
        name: "Turkey on Lane Nine",
        rule: "Bowl 3 strikes in a row in Midnight Lanes.",
        target: 3,
        points: 20,
    },
    AchievementDef {
        id: achievements::PERFECT_300,
        name: "Perfect 300",
        rule: "Bowl a perfect 300 game in Midnight Lanes.",
        target: 1,
        points: 50,
    },
    AchievementDef {
        id: achievements::MIDNIGHT_FORAGER,
        name: "Midnight Forager",
        rule: "Reach pantry 5 in Pantry Mouse.",
        target: 5,
        points: 25,
    },
    AchievementDef {
        id: achievements::CITY_COURIER,
        name: "City Courier",
        rule: "Finish 10 deliveries in Freewheel.",
        target: 10,
        points: 25,
    },
    AchievementDef {
        id: achievements::BLACK_SKY_ACE,
        name: "Black Sky Ace",
        rule: "Reach pilot rank 5 in Neon Rail.",
        target: 5,
        points: 35,
    },
    AchievementDef {
        id: achievements::MASTER_RINGER,
        name: "Master Ringer",
        rule: "Solve 5 peals in Belfry.",
        target: 5,
        points: 20,
    },
    AchievementDef {
        id: achievements::SALOON_SHARK,
        name: "Saloon Shark",
        rule: "Win 3 saloon nights in Riverboat Dice.",
        target: 3,
        points: 20,
    },
    AchievementDef {
        id: achievements::CLEAN_SWEEP,
        name: "Clean Sweep",
        rule: "Win a deal of Fireside Patience.",
        target: 1,
        points: 15,
    },
    AchievementDef {
        id: achievements::INTO_THE_MANOR,
        name: "Into the Manor",
        rule: "Clear 10 floors of Nevermore Manor in Haunted Hallways.",
        target: 10,
        points: 20,
    },
    AchievementDef {
        id: achievements::HEART_OF_THE_MANOR,
        name: "Heart of the Manor",
        rule: "Clear all 100 floors of Nevermore Manor in Haunted Hallways.",
        target: 100,
        points: 45,
    },
    // Cozy and discovery games (215 points)
    AchievementDef {
        id: achievements::LAKE_CHART,
        name: "Chart the Lake",
        rule: "Find all 8 landmarks in Lantern Lake.",
        target: 8,
        points: 25,
    },
    AchievementDef {
        id: achievements::LIVING_TANK,
        name: "Living Tank",
        rule: "Stock 10 sea species in your Tide Pools aquarium.",
        target: 10,
        points: 25,
    },
    AchievementDef {
        id: achievements::ROOFTOP_CHORUS,
        name: "Rooftop Chorus",
        rule: "Reach a harmony of 5 blooming plants in Rooftop Garden.",
        target: 5,
        points: 25,
    },
    AchievementDef {
        id: achievements::FOUR_SEASONS,
        name: "Four Seasons",
        rule: "Complete a full year in Larkfield.",
        target: 1,
        points: 25,
    },
    AchievementDef {
        id: achievements::DOWN_THE_STREAM,
        name: "Down the Stream",
        rule: "Earn a star on all 4 streams in Little Rapids.",
        target: 4,
        points: 20,
    },
    AchievementDef {
        id: achievements::STAR_CHART,
        name: "Star Chart",
        rule: "Trace 8 constellations in Stargazer.",
        target: 8,
        points: 25,
    },
    AchievementDef {
        id: achievements::TEA_SHELF,
        name: "Well-Stocked Shelf",
        rule: "Buy 8 teas in Slow Kettle.",
        target: 8,
        points: 25,
    },
    AchievementDef {
        id: achievements::DAWN_CHORUS,
        name: "Dawn Chorus",
        rule: "Log 8 bird species in your Birdsong Trail guide.",
        target: 8,
        points: 25,
    },
    AchievementDef {
        id: achievements::MEADOW_CHORD,
        name: "Meadow Chord",
        rule: "Create all 6 named chords in Firefly Meadow.",
        target: 6,
        points: 20,
    },
    // Seasonal parlor games (150 points)
    AchievementDef {
        id: achievements::GRAND_FINALE,
        name: "Grand Finale",
        rule: "Clear all 20 shows in Liberty Lights.",
        target: 20,
        points: 25,
    },
    AchievementDef {
        id: achievements::FULL_TABLE,
        name: "Full Table",
        rule: "Earn a star on all 8 courses in Harvest Feast.",
        target: 8,
        points: 25,
    },
    AchievementDef {
        id: achievements::WORKSHOP_HERO,
        name: "Workshop Hero",
        rule: "Finish Story mode in Winter Wonderland.",
        target: 1,
        points: 20,
    },
    AchievementDef {
        id: achievements::FULL_BASKET,
        name: "Full Basket",
        rule: "Clear all 8 meadow rounds in Basket Run.",
        target: 8,
        points: 20,
    },
    AchievementDef {
        id: achievements::ROOFTOP_ARCHER,
        name: "Rooftop Archer",
        rule: "Clear all 6 rooftops in one run of Cupid's Quiver.",
        target: 6,
        points: 20,
    },
    AchievementDef {
        id: achievements::VILLAGE_CEILI,
        name: "Village Ceili",
        rule: "Earn a star on all 12 tunes in Clover Jig.",
        target: 12,
        points: 20,
    },
    AchievementDef {
        id: achievements::PARADE_LEADER,
        name: "Parade Leader",
        rule: "Earn a star on all 8 streets in Dragon Dance.",
        target: 8,
        points: 20,
    },
];

/// Returns live status for all 40 achievements from saved [`Records`].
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

fn raw_progress(id: &str, stats: &ProgressionSnapshot) -> u32 {
    match id {
        achievements::OPEN_FOR_BUSINESS
        | achievements::PARLOR_CIRCUIT
        | achievements::FULL_HOUSE => stats.games_played,
        achievements::TRIPLE_CROWN => {
            u32::from(stats.daily_done)
                + u32::from(stats.weekly_done)
                + u32::from(stats.monthly_done)
        }
        achievements::WEEK_AT_THE_BOARD | achievements::MONTH_AT_THE_BOARD => {
            stats.best_challenge_streak
        }
        achievements::BOARD_REGULAR => stats.challenges_completed,
        achievements::CURIO_CABINET => stats.unlocks_earned,
        achievements::RAISING_THE_BAR => u32::from(stats.has_new_best),

        achievements::CROWN_VAULT => stats.safecracker_cracked,
        achievements::SKYLINE_SPIRE => stats.tightrope_furthest,
        achievements::LUNAR_SURVEY => stats.soft_landing_cleared,
        achievements::DEEP_WATER => stats.sonar_dive_deepest,
        achievements::CLEAR_THE_LINE => stats.signal_box_trains,
        achievements::TURKEY_LANE => stats.midnight_lanes_best_streak,
        achievements::PERFECT_300 => u32::from(stats.midnight_lanes_perfect),
        achievements::MIDNIGHT_FORAGER => stats.pantry_mouse_deepest,
        achievements::CITY_COURIER => stats.freewheel_deliveries,
        achievements::BLACK_SKY_ACE => stats.neon_rail_rank,
        achievements::MASTER_RINGER => stats.belfry_solved,
        achievements::SALOON_SHARK => stats.riverboat_dice_wins,
        achievements::CLEAN_SWEEP => u32::from(stats.fireside_patience_won),
        achievements::INTO_THE_MANOR | achievements::HEART_OF_THE_MANOR => {
            stats.haunted_hallways_cleared
        }

        achievements::LAKE_CHART => stats.lantern_lake_places,
        achievements::LIVING_TANK => stats.tide_pools_species,
        achievements::ROOFTOP_CHORUS => stats.rooftop_garden_harmony,
        achievements::FOUR_SEASONS => stats.larkfield_years,
        achievements::DOWN_THE_STREAM => stats.little_rapids_streams,
        achievements::STAR_CHART => stats.stargazer_constellations,
        achievements::TEA_SHELF => stats.slow_kettle_teas,
        achievements::DAWN_CHORUS => stats.birdsong_trail_species,
        achievements::MEADOW_CHORD => stats.firefly_meadow_chords,

        achievements::GRAND_FINALE => stats.liberty_lights_cleared,
        achievements::FULL_TABLE => stats.harvest_feast_courses,
        achievements::WORKSHOP_HERO => u32::from(stats.winter_wonderland_story),
        achievements::FULL_BASKET => stats.basket_run_cleared,
        achievements::ROOFTOP_ARCHER => stats.cupids_quiver_roofs,
        achievements::VILLAGE_CEILI => stats.clover_jig_tunes,
        achievements::PARADE_LEADER => stats.dragon_dance_streets,
        _ => 0,
    }
}

fn evaluate_achievements(stats: &ProgressionSnapshot) -> Vec<AchievementStatus> {
    ACHIEVEMENTS
        .iter()
        .copied()
        .map(|def| {
            let current = raw_progress(def.id, stats).min(def.target);
            AchievementStatus {
                def,
                current,
                earned: current >= def.target,
            }
        })
        .collect()
}

/// In-game screen listing all 40 Wicket's achievements with earned state and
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

fn achievement_def(id: &str) -> Option<AchievementDef> {
    ACHIEVEMENTS.iter().copied().find(|def| def.id == id)
}

fn report_ids(ctx: &mut Ctx<Parlor>, ids: &[&str], stats: &ProgressionSnapshot, show_banners: bool) {
    let mut batch = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(def) = achievement_def(id) {
            push_milestone(
                &mut batch,
                def.id,
                raw_progress(def.id, stats),
                def.target,
                show_banners,
            );
        }
    }
    if !batch.is_empty() {
        ctx.game_center.report_achievements(&batch);
    }
}

/// Reports game-played progression after a game is marked played.
pub fn on_game_played(ctx: &mut Ctx<Parlor>, game: &str) {
    if !ctx.game_center.is_available() || is_ignored_game(game) {
        return;
    }
    let stats = snapshot(ctx);
    report_ids(
        ctx,
        &[
            achievements::OPEN_FOR_BUSINESS,
            achievements::PARLOR_CIRCUIT,
            achievements::FULL_HOUSE,
        ],
        &stats,
        true,
    );
    if stats.games_played > 0 {
        ctx.game_center
            .submit_score(leaderboards::GAMES_PLAYED, stats.games_played as i64);
    }
}

/// Hook called after a game's tutorial finishes.
pub fn on_tutorial_done(_ctx: &mut Ctx<Parlor>, _game: &str) {}

/// Reports challenge achievements and leaderboards after a challenge run is
/// submitted.
pub fn on_challenge_submitted(
    ctx: &mut Ctx<Parlor>,
    game: &str,
    _period: Period,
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
    report_ids(
        ctx,
        &[
            achievements::TRIPLE_CROWN,
            achievements::WEEK_AT_THE_BOARD,
            achievements::MONTH_AT_THE_BOARD,
            achievements::BOARD_REGULAR,
        ],
        &stats,
        true,
    );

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
    report_ids(ctx, &[achievements::CURIO_CABINET], &stats, true);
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

/// Reports game-specific achievements when a game saves updated progress to
/// [`Records`].
pub fn on_record_stored(ctx: &mut Ctx<Parlor>, key: &str) {
    if !ctx.game_center.is_available() {
        return;
    }
    let ids = game_achievements_for_key(key);
    if ids.is_empty() {
        return;
    }
    let stats = snapshot(ctx);
    report_ids(ctx, ids, &stats, true);
}

/// Silently syncs achievements after cloud records merge into local [`Records`].
pub fn on_records_merged(ctx: &mut Ctx<Parlor>) {
    if ctx.game_center.is_available()
        && matches!(ctx.game_center.auth_state(), AuthState::Authenticated(_))
    {
        sync_all(ctx, false);
    }
}

fn game_achievements_for_key(key: &str) -> &'static [&'static str] {
    match key {
        "safecracker/progress" => &[achievements::CROWN_VAULT],
        "tightrope/scores" => &[achievements::SKYLINE_SPIRE],
        "soft-landing/progress" => &[achievements::LUNAR_SURVEY],
        "sonar-dive/progress" => &[achievements::DEEP_WATER],
        "signal-box/progress" => &[achievements::CLEAR_THE_LINE],
        "midnight-lanes/progress" => &[achievements::TURKEY_LANE, achievements::PERFECT_300],
        "pantry-mouse/progress" => &[achievements::MIDNIGHT_FORAGER],
        "freewheel/progress" => &[achievements::CITY_COURIER],
        "neon-rail/profile" => &[achievements::BLACK_SKY_ACE],
        "belfry/progress" => &[achievements::MASTER_RINGER],
        "riverboat-dice/progress" => &[achievements::SALOON_SHARK],
        "fireside-patience/progress" | "fireside-patience/scores" => &[achievements::CLEAN_SWEEP],
        "haunted-hallways/progress" => &[
            achievements::INTO_THE_MANOR,
            achievements::HEART_OF_THE_MANOR,
        ],
        "lantern-lake/journal" => &[achievements::LAKE_CHART],
        "tide-pools/aquarium" => &[achievements::LIVING_TANK],
        "rooftop-garden/scores" => &[achievements::ROOFTOP_CHORUS],
        "larkfield/progress" => &[achievements::FOUR_SEASONS],
        "little-rapids/progress" => &[achievements::DOWN_THE_STREAM],
        "stargazer/journal" => &[achievements::STAR_CHART],
        "slow-kettle/house" => &[achievements::TEA_SHELF],
        "birdsong-trail/guide" => &[achievements::DAWN_CHORUS],
        "firefly-meadow/journal" => &[achievements::MEADOW_CHORD],
        "liberty-lights/progress" => &[achievements::GRAND_FINALE],
        "harvest-feast/progress" => &[achievements::FULL_TABLE],
        "winter-wonderland/progress" => &[achievements::WORKSHOP_HERO],
        "basket-run/progress" => &[achievements::FULL_BASKET],
        "cupids-quiver/progress" => &[achievements::ROOFTOP_ARCHER],
        "clover-jig/progress" => &[achievements::VILLAGE_CEILI],
        "dragon-dance/progress" => &[achievements::PARADE_LEADER],
        _ => &[],
    }
}

const NEW_BEST_KEY: &str = "parlor/new_best";

fn is_real_new_best(result: ScoreResult) -> bool {
    matches!(result, ScoreResult::NewBest { previous } if previous > 0)
}

fn record_new_best(ctx: &mut Ctx<Parlor>) {
    Records::store(ctx, NEW_BEST_KEY, &true);
    if ctx.game_center.is_available() {
        ctx.game_center
            .unlock_achievement(achievements::RAISING_THE_BAR);
    }
}

/// Syncs all locally saved progression to Game Center. Used with
/// `show_banners = false` on sign-in to backfill offline or pre-update progress.
pub fn sync_all(ctx: &mut Ctx<Parlor>, show_banners: bool) {
    if !ctx.game_center.is_available() {
        return;
    }
    let stats = snapshot(ctx);
    let mut batch = Vec::with_capacity(ACHIEVEMENTS.len());

    for def in ACHIEVEMENTS {
        push_milestone(
            &mut batch,
            def.id,
            raw_progress(def.id, &stats),
            def.target,
            show_banners,
        );
    }

    if !batch.is_empty() {
        ctx.game_center.report_achievements(&batch);
    }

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
    unlocks_earned: u32,
    challenges_completed: u32,
    best_challenge_streak: u32,
    daily_done: bool,
    weekly_done: bool,
    monthly_done: bool,
    best_challenge_score: Option<u64>,
    has_new_best: bool,

    // Game-specific milestones
    safecracker_cracked: u32,
    tightrope_furthest: u32,
    soft_landing_cleared: u32,
    sonar_dive_deepest: u32,
    signal_box_trains: u32,
    midnight_lanes_best_streak: u32,
    midnight_lanes_perfect: bool,
    pantry_mouse_deepest: u32,
    freewheel_deliveries: u32,
    neon_rail_rank: u32,
    belfry_solved: u32,
    riverboat_dice_wins: u32,
    fireside_patience_won: bool,
    haunted_hallways_cleared: u32,
    lantern_lake_places: u32,
    tide_pools_species: u32,
    rooftop_garden_harmony: u32,
    larkfield_years: u32,
    little_rapids_streams: u32,
    stargazer_constellations: u32,
    slow_kettle_teas: u32,
    birdsong_trail_species: u32,
    firefly_meadow_chords: u32,
    liberty_lights_cleared: u32,
    harvest_feast_courses: u32,
    winter_wonderland_story: bool,
    basket_run_cleared: u32,
    cupids_quiver_roofs: u32,
    clover_jig_tunes: u32,
    dragon_dance_streets: u32,
}

fn snapshot(ctx: &mut Ctx<Parlor>) -> ProgressionSnapshot {
    Records::with_entries(ctx, summarize_entries)
}

fn json_u32(value: &Value, field: &str) -> u32 {
    value
        .get(field)
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(u32::MAX as u64) as u32
}

fn json_bool(value: &Value, field: &str) -> bool {
    value.get(field).and_then(Value::as_bool) == Some(true)
}

fn json_object_len(value: &Value, field: &str) -> u32 {
    value
        .get(field)
        .and_then(Value::as_object)
        .map_or(0, |m| m.len().min(u32::MAX as usize) as u32)
}

fn json_positive_map_count(value: &Value, field: &str) -> u32 {
    value
        .get(field)
        .and_then(Value::as_object)
        .map_or(0, |m| {
            m.values()
                .filter(|v| v.as_u64().unwrap_or(0) > 0)
                .count()
                .min(u32::MAX as usize) as u32
        })
}

fn json_positive_array_count(value: &Value, field: &str) -> u32 {
    value
        .get(field)
        .and_then(Value::as_array)
        .map_or(0, |arr| {
            arr.iter()
                .filter(|v| v.as_u64().unwrap_or(0) > 0)
                .count()
                .min(u32::MAX as usize) as u32
        })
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

        // Game-specific records
        match key.as_str() {
            "safecracker/progress" => {
                stats.safecracker_cracked = json_u32(value, "cracked");
            }
            "tightrope/scores" => {
                stats.tightrope_furthest = json_u32(value, "furthest");
            }
            "soft-landing/progress" => {
                stats.soft_landing_cleared = json_u32(value, "cleared");
            }
            "sonar-dive/progress" => {
                stats.sonar_dive_deepest = json_u32(value, "deepest");
            }
            "signal-box/progress" => {
                stats.signal_box_trains = json_u32(value, "trains");
            }
            "midnight-lanes/progress" => {
                stats.midnight_lanes_best_streak = json_u32(value, "best_streak");
                stats.midnight_lanes_perfect = json_bool(value, "perfect");
            }
            "pantry-mouse/progress" => {
                stats.pantry_mouse_deepest = json_u32(value, "deepest");
            }
            "freewheel/progress" => {
                stats.freewheel_deliveries = json_u32(value, "deliveries");
            }
            "neon-rail/profile" => {
                stats.neon_rail_rank = json_u32(value, "rank");
            }
            "belfry/progress" => {
                if let Some(boards) = value.get("boards").and_then(Value::as_object) {
                    stats.belfry_solved = boards.values().fold(0u32, |acc, board| {
                        acc.saturating_add(json_u32(board, "solved"))
                    });
                }
            }
            "riverboat-dice/progress" => {
                stats.riverboat_dice_wins = json_u32(value, "wins");
            }
            "fireside-patience/progress" => {
                if json_u32(value, "wins") > 0 {
                    stats.fireside_patience_won = true;
                }
            }
            "fireside-patience/scores" => {
                if value.as_object().is_some_and(|m| !m.is_empty()) {
                    stats.fireside_patience_won = true;
                }
            }
            "haunted-hallways/progress" => {
                stats.haunted_hallways_cleared = json_u32(value, "cleared");
            }
            "lantern-lake/journal" => {
                stats.lantern_lake_places = json_positive_map_count(value, "found");
            }
            "tide-pools/aquarium" => {
                stats.tide_pools_species = json_positive_map_count(value, "counts");
            }
            "rooftop-garden/scores" => {
                stats.rooftop_garden_harmony = json_u32(value, "harmony");
            }
            "larkfield/progress" => {
                stats.larkfield_years = json_u32(value, "years");
            }
            "little-rapids/progress" => {
                if let Some(stars) = value.get("stars").and_then(Value::as_array) {
                    let mut streams: BTreeSet<&str> = BTreeSet::new();
                    for pair in stars {
                        if let Some(items) = pair.as_array() {
                            let id = items.first().and_then(Value::as_str);
                            let count = items.get(1).and_then(Value::as_u64).unwrap_or(0);
                            if let Some(id) = id.filter(|_| count > 0) {
                                streams.insert(id);
                            }
                        }
                    }
                    stats.little_rapids_streams = streams.len().min(u32::MAX as usize) as u32;
                }
            }
            "stargazer/journal" => {
                stats.stargazer_constellations = json_object_len(value, "logged");
            }
            "slow-kettle/house" => {
                if let Some(teas) = value.get("teas").and_then(Value::as_array) {
                    stats.slow_kettle_teas = teas.len().min(u32::MAX as usize) as u32;
                }
            }
            "birdsong-trail/guide" => {
                stats.birdsong_trail_species = json_object_len(value, "entries");
            }
            "firefly-meadow/journal" => {
                stats.firefly_meadow_chords = json_positive_map_count(value, "chords");
            }
            "liberty-lights/progress" => {
                if let Some(cleared) = value.get("cleared").and_then(Value::as_array) {
                    let unique: BTreeSet<u64> =
                        cleared.iter().filter_map(Value::as_u64).collect();
                    stats.liberty_lights_cleared = unique.len().min(u32::MAX as usize) as u32;
                }
            }
            "harvest-feast/progress" => {
                stats.harvest_feast_courses = json_positive_array_count(value, "stars");
            }
            "winter-wonderland/progress" => {
                stats.winter_wonderland_story = json_bool(value, "story");
            }
            "basket-run/progress" => {
                stats.basket_run_cleared = json_u32(value, "cleared");
            }
            "cupids-quiver/progress" => {
                stats.cupids_quiver_roofs = json_u32(value, "best_roofs");
            }
            "clover-jig/progress" => {
                stats.clover_jig_tunes = json_positive_map_count(value, "stars");
            }
            "dragon-dance/progress" => {
                stats.dragon_dance_streets = json_positive_array_count(value, "stars");
            }
            _ => {}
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
    use serde_json::json;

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
    fn catalog_matches_game_center_point_and_id_constraints() {
        assert_eq!(ACHIEVEMENTS.len(), 40);
        assert!(ACHIEVEMENTS.len() <= 100);
        let total_points: u32 = ACHIEVEMENTS.iter().map(|a| u32::from(a.points)).sum();
        assert_eq!(total_points, 1000);

        let mut ids = BTreeSet::new();
        for def in ACHIEVEMENTS {
            assert!(
                def.id.starts_with("net.orinks.wickets.ach."),
                "bad id: {}",
                def.id
            );
            assert!(ids.insert(def.id), "duplicate id: {}", def.id);
            assert!(def.points > 0 && def.points <= 100, "bad points: {}", def.id);
            assert!(def.target >= 1, "bad target: {}", def.id);
            assert!(!def.name.is_empty());
            assert!(def.rule.ends_with('.'));
        }
    }

    #[test]
    fn longest_streak_handles_gaps_and_duplicates() {
        assert_eq!(longest_consecutive_days(&mut []), 0);
        assert_eq!(longest_consecutive_days(&mut [10]), 1);
        assert_eq!(longest_consecutive_days(&mut [12, 10, 11, 11, 15, 16]), 3);
    }

    #[test]
    fn games_played_scores_and_unlocks_report_progress() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();
        sign_in(&mut h, &fake);

        crate::tutorial::mark_played(&mut h.app.ctx, "belfry");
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
            .any(|a| a.id == achievements::OPEN_FOR_BUSINESS && a.completed && a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::PARLOR_CIRCUIT
                && (a.percent_complete - 10.0).abs() < 1e-6
                && !a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::RAISING_THE_BAR && a.completed && a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::CURIO_CABINET
                && (a.percent_complete - 20.0).abs() < 1e-6
                && !a.show_banner));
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
    fn challenges_report_streaks_triple_crown_and_filter_relaxed_scores() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();
        sign_in(&mut h, &fake);

        for (day, period, pace, score) in [
            (10, Period::Daily, Pace::Normal, 1200),
            (11, Period::Weekly, Pace::Relaxed, 9999),
            (12, Period::Monthly, Pace::Quick, 1800),
            (13, Period::Daily, Pace::Normal, 900),
            (14, Period::Daily, Pace::Normal, 950),
            (15, Period::Daily, Pace::Normal, 1000),
            (16, Period::Daily, Pace::Normal, 1100),
        ] {
            h.app.ctx.game.today = Some(Date::new(2026, 10, day));
            let c = Challenge::current(&h.app.ctx, "tightrope", period);
            Challenges::submit_at(&mut h.app.ctx, &c, pace, score);
        }

        let guard = state.lock().unwrap();
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::TRIPLE_CROWN && a.completed && a.show_banner));
        assert!(guard
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::WEEK_AT_THE_BOARD && a.completed && a.show_banner));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::CHALLENGE_STREAK && s.score == 7));
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::CHALLENGES_COMPLETED && s.score == 7));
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
    fn sign_in_silently_backfills_parlor_and_game_specific_progress() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();

        // Progress earned before sign-in (with dormant/unauthenticated bridge).
        h.app.ctx.game.today = Some(Date::new(2026, 10, 16));
        crate::tutorial::mark_played(&mut h.app.ctx, "belfry");
        let list = [
            Unlock::new("u1", "Group", "Item 1", "Rule.", "About."),
            Unlock::new("u2", "Group", "Item 2", "Rule.", "About."),
            Unlock::new("u3", "Group", "Item 3", "Rule.", "About."),
            Unlock::new("u4", "Group", "Item 4", "Rule.", "About."),
            Unlock::new("u5", "Group", "Item 5", "Rule.", "About."),
        ];
        Unlocks::earn_all(&mut h.app.ctx, "belfry", &list, &["u1", "u2", "u3", "u4", "u5"]);
        let c = Challenge::current(&h.app.ctx, "belfry", Period::Weekly);
        Challenges::submit(&mut h.app.ctx, &c, 450);
        Records::store(&mut h.app.ctx, "safecracker/progress", &json!({ "cracked": 10 }));
        Records::store(&mut h.app.ctx, "midnight-lanes/progress", &json!({ "best_streak": 3, "perfect": true }));

        // Nothing sent while unauthenticated.
        assert!(state.lock().unwrap().reported_achievements.is_empty());
        assert!(state.lock().unwrap().submitted_scores.is_empty());

        // Sign-in completes -> pump backfills silently (show_banner = false).
        sign_in(&mut h, &fake);

        let guard = state.lock().unwrap();
        for expected in [
            achievements::OPEN_FOR_BUSINESS,
            achievements::CURIO_CABINET,
            achievements::CROWN_VAULT,
            achievements::TURKEY_LANE,
            achievements::PERFECT_300,
        ] {
            assert!(
                guard
                    .reported_achievements
                    .iter()
                    .any(|a| a.id == expected && a.completed && !a.show_banner),
                "missing silent backfill for {expected}"
            );
        }
        assert!(guard
            .submitted_scores
            .iter()
            .any(|s| s.leaderboard_id == leaderboards::BEST_CHALLENGE_SCORE && s.score == 450));
    }

    #[test]
    fn game_specific_records_report_live_and_evaluate_on_desktop() {
        let (mut h, fake) = with_fake_gc();
        let state = fake.state();
        sign_in(&mut h, &fake);

        // Store game-specific progress across every public game.
        Records::store(&mut h.app.ctx, "safecracker/progress", &json!({ "cracked": 10 }));
        Records::record(&mut h.app.ctx, "tightrope", "furthest", 10);
        Records::store(&mut h.app.ctx, "soft-landing/progress", &json!({ "cleared": 3 }));
        Records::store(&mut h.app.ctx, "sonar-dive/progress", &json!({ "deepest": 4 }));
        Records::store(&mut h.app.ctx, "signal-box/progress", &json!({ "trains": 25 }));
        Records::store(
            &mut h.app.ctx,
            "midnight-lanes/progress",
            &json!({ "best_streak": 3, "perfect": true }),
        );
        Records::store(&mut h.app.ctx, "pantry-mouse/progress", &json!({ "deepest": 5 }));
        Records::store(&mut h.app.ctx, "freewheel/progress", &json!({ "deliveries": 10 }));
        Records::store(&mut h.app.ctx, "neon-rail/profile", &json!({ "rank": 5 }));
        Records::store(
            &mut h.app.ctx,
            "belfry/progress",
            &json!({ "boards": { "4": { "solved": 3 }, "5": { "solved": 2 } } }),
        );
        Records::store(&mut h.app.ctx, "riverboat-dice/progress", &json!({ "wins": 3 }));
        Records::store(&mut h.app.ctx, "fireside-patience/progress", &json!({ "wins": 1 }));
        Records::store(&mut h.app.ctx, "haunted-hallways/progress", &json!({ "cleared": 100 }));
        Records::store(
            &mut h.app.ctx,
            "lantern-lake/journal",
            &json!({ "found": { "a": 1, "b": 1, "c": 1, "d": 1, "e": 1, "f": 1, "g": 1, "h": 1 } }),
        );
        Records::store(
            &mut h.app.ctx,
            "tide-pools/aquarium",
            &json!({ "counts": { "s1": 1, "s2": 1, "s3": 1, "s4": 1, "s5": 1, "s6": 1, "s7": 1, "s8": 1, "s9": 1, "s10": 1 } }),
        );
        Records::record(&mut h.app.ctx, "rooftop-garden", "harmony", 5);
        Records::store(&mut h.app.ctx, "larkfield/progress", &json!({ "years": 1 }));
        Records::store(
            &mut h.app.ctx,
            "little-rapids/progress",
            &json!({ "stars": [["meadow", 2], ["mill", 1], ["gorge", 3], ["estuary", 1]] }),
        );
        Records::store(
            &mut h.app.ctx,
            "stargazer/journal",
            &json!({ "logged": { "c1": "d", "c2": "d", "c3": "d", "c4": "d", "c5": "d", "c6": "d", "c7": "d", "c8": "d" } }),
        );
        Records::store(
            &mut h.app.ctx,
            "slow-kettle/house",
            &json!({ "teas": ["t1", "t2", "t3", "t4", "t5", "t6", "t7", "t8"] }),
        );
        Records::store(
            &mut h.app.ctx,
            "birdsong-trail/guide",
            &json!({ "entries": { "b1": {}, "b2": {}, "b3": {}, "b4": {}, "b5": {}, "b6": {}, "b7": {}, "b8": {} } }),
        );
        Records::store(
            &mut h.app.ctx,
            "firefly-meadow/journal",
            &json!({ "chords": { "c1": 1, "c2": 1, "c3": 1, "c4": 1, "c5": 1, "c6": 1 } }),
        );
        Records::store(
            &mut h.app.ctx,
            "liberty-lights/progress",
            &json!({ "cleared": (1..=20).collect::<Vec<u32>>() }),
        );
        Records::store(
            &mut h.app.ctx,
            "harvest-feast/progress",
            &json!({ "stars": [1, 2, 3, 1, 1, 2, 1, 3] }),
        );
        Records::store(&mut h.app.ctx, "winter-wonderland/progress", &json!({ "story": true }));
        Records::store(&mut h.app.ctx, "basket-run/progress", &json!({ "cleared": 8 }));
        Records::store(&mut h.app.ctx, "cupids-quiver/progress", &json!({ "best_roofs": 6 }));
        Records::store(
            &mut h.app.ctx,
            "clover-jig/progress",
            &json!({ "stars": { "t1": 1, "t2": 1, "t3": 1, "t4": 1, "t5": 1, "t6": 1, "t7": 1, "t8": 1, "t9": 1, "t10": 1, "t11": 1, "t12": 1 } }),
        );
        Records::store(
            &mut h.app.ctx,
            "dragon-dance/progress",
            &json!({ "stars": [1, 1, 1, 1, 1, 1, 1, 1] }),
        );

        let list = achievements_status(&mut h.app.ctx);
        let game_ids = [
            achievements::CROWN_VAULT,
            achievements::SKYLINE_SPIRE,
            achievements::LUNAR_SURVEY,
            achievements::DEEP_WATER,
            achievements::CLEAR_THE_LINE,
            achievements::TURKEY_LANE,
            achievements::PERFECT_300,
            achievements::MIDNIGHT_FORAGER,
            achievements::CITY_COURIER,
            achievements::BLACK_SKY_ACE,
            achievements::MASTER_RINGER,
            achievements::SALOON_SHARK,
            achievements::CLEAN_SWEEP,
            achievements::INTO_THE_MANOR,
            achievements::HEART_OF_THE_MANOR,
            achievements::LAKE_CHART,
            achievements::LIVING_TANK,
            achievements::ROOFTOP_CHORUS,
            achievements::FOUR_SEASONS,
            achievements::DOWN_THE_STREAM,
            achievements::STAR_CHART,
            achievements::TEA_SHELF,
            achievements::DAWN_CHORUS,
            achievements::MEADOW_CHORD,
            achievements::GRAND_FINALE,
            achievements::FULL_TABLE,
            achievements::WORKSHOP_HERO,
            achievements::FULL_BASKET,
            achievements::ROOFTOP_ARCHER,
            achievements::VILLAGE_CEILI,
            achievements::PARADE_LEADER,
        ];
        assert_eq!(game_ids.len(), 31);

        let guard = state.lock().unwrap();
        for id in game_ids {
            let status = list.iter().find(|s| s.def.id == id).unwrap();
            assert!(status.earned, "desktop status not earned for {id}");
            assert!(
                guard
                    .reported_achievements
                    .iter()
                    .any(|a| a.id == id && a.completed && a.show_banner),
                "Game Center live report missing for {id}"
            );
        }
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

        // Progress counter boards must not unlock RAISING_THE_BAR.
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
            .any(|a| a.id == achievements::RAISING_THE_BAR));

        // Challenge NewBest unlocks RAISING_THE_BAR.
        h.app.ctx.game.today = Some(Date::new(2026, 4, 10));
        let c = Challenge::current(&h.app.ctx, "belfry", Period::Daily);
        Challenges::submit(&mut h.app.ctx, &c, 100);
        assert!(!state
            .lock()
            .unwrap()
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::RAISING_THE_BAR));
        Challenges::submit(&mut h.app.ctx, &c, 250);
        assert!(state
            .lock()
            .unwrap()
            .reported_achievements
            .iter()
            .any(|a| a.id == achievements::RAISING_THE_BAR && a.completed));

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
            .any(|a| a.id == achievements::RAISING_THE_BAR && a.completed && !a.show_banner));

        // Beating a saved zero challenge score unlocks RAISING_THE_BAR.
        let mut h3 = Headless::new(Default::default(), Base);
        h3.app.ctx.game.today = Some(Date::new(2026, 4, 11));
        let c3 = Challenge::current(&h3.app.ctx, "belfry", Period::Daily);
        Challenges::submit(&mut h3.app.ctx, &c3, 0);
        assert!(!achievements_status(&mut h3.app.ctx)
            .iter()
            .find(|a| a.def.id == achievements::RAISING_THE_BAR)
            .unwrap()
            .earned);
        Challenges::submit(&mut h3.app.ctx, &c3, 50);
        assert!(achievements_status(&mut h3.app.ctx)
            .iter()
            .find(|a| a.def.id == achievements::RAISING_THE_BAR)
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
        Records::store(&mut h.app.ctx, "tightrope/challenges", &legacy_challenges);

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

        // Live zero-score normal challenge also submits.
        drop(guard);
        h.app.ctx.game.today = Some(Date::new(2026, 4, 12));
        let c = Challenge::current(&h.app.ctx, "belfry", Period::Daily);
        Challenges::submit_at(&mut h.app.ctx, &c, Pace::Normal, 0);
        assert!(state
            .lock()
            .unwrap()
            .submitted_scores
            .iter()
            .filter(|s| s.leaderboard_id == leaderboards::BEST_CHALLENGE_SCORE && s.score == 0)
            .count()
            >= 2);
    }

    #[test]
    fn desktop_tracks_achievements_and_screen_lists_progress() {
        // Default Headless has no Game Center backend (same as desktop).
        let mut h = Headless::new(Default::default(), Base);
        assert!(!h.app.ctx.game_center.is_available());
        assert_eq!(earned_count(&mut h.app.ctx), (0, ACHIEVEMENTS.len()));

        h.app.ctx.game.today = Some(Date::new(2026, 10, 16));
        crate::tutorial::mark_played(&mut h.app.ctx, "belfry");
        Records::record(&mut h.app.ctx, "belfry", "best", 100);
        Records::record(&mut h.app.ctx, "belfry", "best", 250);
        Records::store(&mut h.app.ctx, "safecracker/progress", &json!({ "cracked": 4 }));
        Records::store(&mut h.app.ctx, "fireside-patience/scores", &json!({ "deal 1": 80 }));

        let list = achievements_status(&mut h.app.ctx);
        assert_eq!(list.len(), ACHIEVEMENTS.len());
        assert_eq!(earned_count(&mut h.app.ctx), (3, ACHIEVEMENTS.len()));

        let first = list
            .iter()
            .find(|a| a.def.id == achievements::OPEN_FOR_BUSINESS)
            .unwrap();
        assert!(first.earned);
        assert_eq!(first.row_label(), "Open for Business, earned");

        let circuit = list
            .iter()
            .find(|a| a.def.id == achievements::PARLOR_CIRCUIT)
            .unwrap();
        assert!(!circuit.earned);
        assert_eq!(circuit.row_label(), "Parlor Circuit, 2 of 10");

        let crown = list
            .iter()
            .find(|a| a.def.id == achievements::CROWN_VAULT)
            .unwrap();
        assert!(!crown.earned);
        assert_eq!(crown.row_label(), "Crown Vault, 4 of 10");

        let sweep = list
            .iter()
            .find(|a| a.def.id == achievements::CLEAN_SWEEP)
            .unwrap();
        assert!(sweep.earned);

        let raising = list
            .iter()
            .find(|a| a.def.id == achievements::RAISING_THE_BAR)
            .unwrap();
        assert!(raising.earned);

        h.app.ctx.push(AchievementsScreen::new());
        h.frame(0.0);
        let items = crate::menus::rows_of(&h.app.top_lines());
        assert_eq!(items.len(), ACHIEVEMENTS.len() + 2);
        assert_eq!(
            items[0],
            format!("3 of {} earned", ACHIEVEMENTS.len())
        );
        assert_eq!(items[1], "Open for Business, earned");
        assert_eq!(items.last().unwrap(), "Back");
    }
}
