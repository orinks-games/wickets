//! Update channels: stable, beta and alpha.
//!
//! Every released copy follows one channel (Settings, Update channel).
//! New work goes out on alpha first, moves to beta to be refined, then to
//! stable. Everything merges to main, so a game or feature that is not
//! ready for every player names its [`Stage`], and a copy released on a
//! steadier channel leaves it out. A stable copy shows stable work only; a
//! beta copy shows beta and stable work; an alpha copy shows everything.
//! A developer build (no update key) shows everything too.
//!
//! Promoting work is one edit: change its stage in [`GAMES`], or the stage
//! a game passes to [`shows`] for a feature, and release on that channel.
//!
//! Work at [`Stage::Testers`] goes further back still: an alpha copy shows
//! it only while the player is a tester, an orinks.net account Orinks
//! flagged (see `testers`). What a copy shows is one explicit state,
//! [`View`]: the copy's stage and who is playing it. Everything that gates
//! work reads it through [`shows`].

use std::cell::Cell;

/// The channels a player can follow, the default first, as
/// [`hearken::UpdateConfig::channels`] takes them.
pub const CHANNELS: [&str; 3] = ["stable", "beta", "alpha"];

/// The channels whose players install only packages built for them
/// ([`hearken::UpdateConfig::own_build`]). An alpha copy lists alpha-only
/// games, and a package built for beta or stable would hide them, so an
/// alpha player's copy ignores any update that is not an alpha package.
/// Releases publish only their own channel's manifest anyway
/// (`tools/check_channel_manifests.py`); this covers manifests already
/// published another way.
pub const OWN_BUILD: [&str; 1] = ["alpha"];

/// How ready a game or feature is, and so which copies show it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stage {
    /// Still being built: developer builds only, never a released copy.
    Dev,
    /// Ready for testers: alpha copies, for tester accounts only.
    Testers,
    /// On the edge: alpha copies only.
    Alpha,
    /// Being refined: beta and alpha copies.
    Beta,
    /// For every player.
    Stable,
}

impl Stage {
    /// The stage a channel's copies are built for. A name the game does not
    /// know is treated as stable, so nothing unready leaks through it.
    pub fn of_channel(channel: &str) -> Stage {
        match channel {
            "alpha" => Stage::Alpha,
            "beta" => Stage::Beta,
            _ => Stage::Stable,
        }
    }

    /// The channel's name, as Settings says it.
    pub fn channel(self) -> &'static str {
        match self {
            Stage::Dev => "dev",
            Stage::Testers => "testers",
            Stage::Alpha => "alpha",
            Stage::Beta => "beta",
            Stage::Stable => "stable",
        }
    }
}

/// Games not yet on stable, by id, with their stage. A game not listed is
/// stable.
pub const GAMES: &[(&str, Stage)] = &[
];

/// The stage of the game `id`.
pub fn game_stage(id: &str) -> Stage {
    GAMES
        .iter()
        .find(|(g, _)| *g == id)
        .map_or(Stage::Stable, |(_, s)| *s)
}

/// Who is playing this copy, as far as gated work goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Player {
    /// Everyone, until orinks.net says otherwise.
    #[default]
    Everyone,
    /// A connected account the site flags as a tester.
    Tester,
}

/// What this copy shows: the stage it was built for, and who plays it.
/// The one place the gate is decided; [`View::shows`] is the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct View {
    pub copy: Stage,
    pub player: Player,
}

impl View {
    /// This copy and its player, now.
    pub fn now() -> View {
        View {
            copy: copy_stage(),
            player: player(),
        }
    }

    /// The furthest-back stage this view shows. A developer build shows
    /// everything; an alpha copy shows tester work to testers only; beta
    /// and stable copies never show it, testers or not.
    pub fn reach(self) -> Stage {
        match (self.copy, self.player) {
            (Stage::Alpha, Player::Tester) => Stage::Testers,
            (copy, _) => copy,
        }
    }

    /// Whether this view shows work at `stage`.
    pub fn shows(self, stage: Stage) -> bool {
        stage >= self.reach()
    }
}

thread_local! {
    static PINNED: Cell<Option<Stage>> = const { Cell::new(None) };
    static PLAYER: Cell<Player> = const { Cell::new(Player::Everyone) };
    static PINNED_PLAYER: Cell<Option<Player>> = const { Cell::new(None) };
}

/// Who plays this copy: set once a frame from the tester answer (see
/// `testers`).
pub fn set_player(player: Player) {
    PLAYER.with(|p| p.set(player));
}

/// Makes this thread play as `player` whatever the tester answer says,
/// for tests; `None` goes back to the answer.
pub fn pin_player(player: Option<Player>) {
    PINNED_PLAYER.with(|p| p.set(player));
}

/// Who plays this copy: a test's pinned player, a debug build's preview,
/// else the last answer.
pub fn player() -> Player {
    if let Some(player) = PINNED_PLAYER.with(Cell::get) {
        return player;
    }
    if preview_tester() {
        return Player::Tester;
    }
    PLAYER.with(Cell::get)
}

/// Makes this thread act as a copy built for `stage`, for tests; `None`
/// goes back to this build's own.
pub fn pin(stage: Option<Stage>) {
    PINNED.with(|p| p.set(stage));
}

/// The stage this copy was built for: its release channel's, or dev for
/// a developer build, which shows everything.
pub fn copy_stage() -> Stage {
    if let Some(stage) = PINNED.with(Cell::get) {
        return stage;
    }
    if let Some(stage) = preview_copy() {
        return stage;
    }
    hearken::update::Running::baked()
        .map(|r| Stage::of_channel(&r.channel))
        .or_else(|| store_channel().map(Stage::of_channel))
        .unwrap_or(Stage::Dev)
}

/// `ECHO_PARLOR_COPY` ("alpha", "beta" or "stable"): a debug build acts as
/// a copy built for that channel, for play tests. Debug builds only.
fn preview_copy() -> Option<Stage> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var("ECHO_PARLOR_COPY").ok().map(|c| Stage::of_channel(&c))
}

/// `ECHO_PARLOR_TESTER=1`: a debug build plays as a tester without a
/// flagged account, for play tests. Debug builds only.
pub fn preview_tester() -> bool {
    cfg!(debug_assertions) && std::env::var("ECHO_PARLOR_TESTER").is_ok_and(|v| v == "1")
}

/// The channel a copy with no updater of its own was built for, as an
/// iPhone build is: the App Store updates it, so it carries no update
/// identity to read the channel from. The build names the channel in
/// `WICKETS_CHANNEL` (see docs/ios-testflight.md).
fn store_channel() -> Option<&'static str> {
    option_env!("WICKETS_CHANNEL").filter(|channel| !channel.is_empty())
}

/// Whether this copy shows work at `stage`, to the player playing it now.
pub fn shows(stage: Stage) -> bool {
    View::now().shows(stage)
}

/// Whether tester work shows now: a tester on an alpha copy, or a
/// developer build.
pub fn shows_testers() -> bool {
    shows(Stage::Testers)
}

/// Whether this copy lists the game `id`.
pub fn shows_game(id: &str) -> bool {
    shows(game_stage(id))
}

/// Keeps a player on the channel their copy came from. A player who
/// downloads a beta or alpha copy by hand has made no choice in Settings,
/// so their copy follows its own channel. Saving the choice preserves it
/// when a player manually installs a build from another channel.
/// Returns whether it saved.
pub fn keep_copy_channel(ctx: &mut hearken::Ctx<crate::Parlor>) -> bool {
    if ctx.settings.updates.channel.is_some() {
        return false;
    }
    let Some(channel) = ctx.updates.running().map(|r| r.channel.clone()) else {
        return false;
    };
    if channel == CHANNELS[0] || !CHANNELS.contains(&channel.as_str()) {
        return false;
    }
    ctx.settings.updates.channel = Some(channel);
    ctx.save_settings();
    true
}

#[cfg(test)]
mod view_tests {
    use super::*;

    #[test]
    fn tester_work_shows_on_alpha_to_testers_and_in_dev_builds_only() {
        let cases = [
            (Stage::Dev, Player::Everyone, true),
            (Stage::Dev, Player::Tester, true),
            (Stage::Alpha, Player::Everyone, false),
            (Stage::Alpha, Player::Tester, true),
            (Stage::Beta, Player::Tester, false),
            (Stage::Stable, Player::Tester, false),
        ];
        for (copy, player, shows) in cases {
            let view = View { copy, player };
            assert_eq!(view.shows(Stage::Testers), shows, "{view:?}");
            // Alpha work is the copy's alone: a tester sees no more of it.
            assert_eq!(view.shows(Stage::Alpha), copy <= Stage::Alpha, "{view:?}");
            assert!(!view.shows(Stage::Dev) || copy == Stage::Dev, "{view:?}");
        }
    }
}

#[cfg(test)]
mod own_build_tests {
    use hearken::Game;

    #[test]
    fn alpha_players_take_only_alpha_packages() {
        let config = crate::Parlor::updates().expect("released copies update");
        assert_eq!(config.own_build, ["alpha"]);
    }
}
