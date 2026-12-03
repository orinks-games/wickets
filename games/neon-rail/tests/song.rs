//! The run's song: each sector after a break opens the next section, and
//! the corridor quickens as it goes.
use neon_rail::rules::{Loadout, Mode, Run};
use neon_rail::screens::{song_plan, song_speed};
use parlor_core::Rng;

#[test]
fn each_sector_after_a_break_opens_the_next_section() {
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    assert_eq!(song_plan(&run).unwrap().section, 0);
    // Back from the route menu: the cleared sector is still current.
    run.sectors_cleared = 1;
    run.current_sector = Some(0);
    assert_eq!(song_plan(&run).unwrap().section, 2);
    run.sectors_cleared = 2;
    run.current_sector = Some(1);
    assert_eq!(song_plan(&run).unwrap().section, 3);
}

#[test]
fn the_corridor_quickens_each_sector_and_other_runs_keep_their_speed() {
    let mut run = Run::challenge(Loadout::default(), 0);
    assert_eq!(song_speed(&run), 1.0);
    run.current_sector = Some(3);
    assert!((song_speed(&run) - 1.096).abs() < 1e-4);
    run.current_sector = Some(5);
    let top = song_speed(&run);
    run.current_sector = Some(9);
    assert_eq!(song_speed(&run), top);
    let other = Run::roguelite(Mode::Endless, Loadout::default(), 0, Rng::seeded(4));
    assert_eq!(song_speed(&other), 1.0);
    assert!(song_plan(&Run::tutorial(Loadout::default(), 0)).is_none());
}

#[test]
fn every_run_but_the_tutorial_writes_its_song_live() {
    let run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    assert!(song_plan(&run).unwrap().live);
    assert!(
        song_plan(&Run::challenge(Loadout::default(), 0))
            .unwrap()
            .live
    );
}

#[test]
fn a_calm_steady_run_keeps_its_song() {
    use neon_rail::music::Director;
    let run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    let mut director = Director::new(&run);
    // Nothing changes in play, so nothing changes in the music, however long.
    for _ in 0..1200 {
        assert!(director.update(&run, 0.1).is_none());
    }
}

#[test]
fn play_that_builds_nudges_the_song_then_turns_it() {
    use neon_rail::music::{Change, Director, GAP_S, NUDGES_PER_TURN, NUDGE_GAP_S};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    let mut director = Director::new(&run);
    let mut changes = Vec::new();
    let mut t = 0.0;
    // The multiplier climbs a step every 10 seconds, as clean play does.
    while t < 120.0 {
        run.multiplier = 1 + (t / 10.0) as i32;
        if let Some(c) = director.update(&run, 0.1) {
            changes.push((t, c));
        }
        t += 0.1;
    }
    let first_turn = changes
        .iter()
        .position(|(_, c)| matches!(c, Change::Turn(_)))
        .expect("building play turns the song in the end");
    assert!(first_turn as u32 >= 1, "a nudge leads the way: {changes:?}");
    assert!(first_turn as u32 <= NUDGES_PER_TURN, "{changes:?}");
    assert!(changes[first_turn].0 >= GAP_S - 0.2);
    for w in changes.windows(2) {
        assert!(w[1].0 - w[0].0 >= NUDGE_GAP_S - 0.2, "{changes:?}");
    }
}

#[test]
fn a_held_change_of_mood_nudges_first_and_a_blip_does_nothing() {
    use neon_rail::music::{Change, Director, GAP_S, HOLD_S};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    let mut director = Director::new(&run);
    // A moment of stress, gone at once: eased away, nothing changes.
    run.stress = neon_rail::rules::MAX_STRESS;
    assert!(director.update(&run, 0.3).is_none());
    run.stress = 0;
    for _ in 0..100 {
        assert!(director.update(&run, 0.1).is_none());
    }
    // Stress that holds: a nudge toward it first, then a turn.
    run.stress = neon_rail::rules::MAX_STRESS;
    run.hull = run.loadout.max_hull / 3;
    let mut got = Vec::new();
    for _ in 0..((GAP_S + 40.0) * 10.0) as usize {
        if let Some(c) = director.update(&run, 0.1) {
            got.push(c);
        }
    }
    assert!(matches!(got.first(), Some(Change::Nudge(_))), "{got:?}");
    let turn = got.iter().find_map(|c| match c {
        Change::Turn(t) => Some(*t),
        _ => None,
    });
    assert!(turn.expect("then it turns").tension >= 0.5);
    let _ = HOLD_S;
}

#[test]
fn steady_good_play_moves_the_song_on_slowly() {
    use neon_rail::music::{Change, Director, NUDGE_GAP_S};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    run.multiplier = 5;
    let mut director = Director::new(&run);
    let mut changes = Vec::new();
    let mut t = 0.0;
    // The mood holds still, but something is met well every 2.5 seconds.
    while t < 240.0 {
        if (t % 2.5) < 0.1 {
            run.stats.threaded += 1;
        }
        if let Some(c) = director.update(&run, 0.1) {
            changes.push((t, c));
        }
        t += 0.1;
    }
    assert!(changes.len() >= 3, "{changes:?}");
    assert!(
        changes[0].0 >= NUDGE_GAP_S && changes[0].0 < 60.0,
        "{changes:?}"
    );
    assert!(
        matches!(changes[0].1, Change::Nudge(_)),
        "small steps first"
    );
    assert!(
        changes.iter().any(|(_, c)| matches!(c, Change::Turn(_))),
        "{changes:?}"
    );
}

#[test]
fn one_hit_does_not_swing_the_song_down_and_back() {
    use neon_rail::music::{Change, Director};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    run.multiplier = 5;
    let mut director = Director::new(&run);
    for _ in 0..600 {
        director.update(&run, 0.1);
    }
    // A hit drops the multiplier; it is built back up 12 seconds later.
    run.multiplier = 2;
    let mut got = Vec::new();
    for i in 0..300 {
        if i == 120 {
            run.multiplier = 5;
        }
        if let Some(c) = director.update(&run, 0.1) {
            got.push(c);
        }
    }
    assert!(!got.iter().any(|c| matches!(c, Change::Turn(_))), "{got:?}");
}

#[test]
fn a_hit_cannot_cash_in_nudges_that_good_play_earned() {
    use neon_rail::music::{Change, Director};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    run.multiplier = 5;
    let mut director = Director::new(&run);
    // Good play builds two nudges.
    let mut nudges = 0;
    let mut t = 0.0;
    while nudges < 2 {
        if (t % 2.5) < 0.1 {
            run.stats.threaded += 1;
        }
        if let Some(c) = director.update(&run, 0.1) {
            assert!(matches!(c, Change::Nudge(_)), "{c:?}");
            nudges += 1;
        }
        t += 0.1;
        assert!(t < 200.0);
    }
    // A hit drops the multiplier for 20 seconds: at most a nudge, no turn.
    run.multiplier = 1;
    run.hull -= 12;
    let mut got = Vec::new();
    for i in 0..400 {
        if i == 200 {
            run.multiplier = 5;
        }
        if let Some(c) = director.update(&run, 0.1) {
            got.push(c);
        }
    }
    assert!(!got.iter().any(|c| matches!(c, Change::Turn(_))), "{got:?}");
}

#[test]
fn a_mood_that_holds_after_a_build_still_gets_its_turn() {
    use neon_rail::music::{Change, Director};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    run.multiplier = 5;
    let mut director = Director::new(&run);
    // Good play builds three nudges, short of the turn's gap.
    let mut nudges = 0;
    let mut t = 0.0;
    while nudges < 3 {
        if (t % 1.0) < 0.1 {
            run.stats.threaded += 1;
        }
        if let Some(Change::Nudge(_)) = director.update(&run, 0.1) {
            nudges += 1;
        }
        t += 0.1;
        assert!(t < 200.0);
    }
    // Then the run turns tense and stays so: the music must not freeze.
    run.stress = neon_rail::rules::MAX_STRESS;
    run.hull = run.loadout.max_hull / 3;
    let mut turned = false;
    for _ in 0..900 {
        if let Some(Change::Turn(turn)) = director.update(&run, 0.1) {
            turned = turn.tension >= 0.5;
            break;
        }
    }
    assert!(turned, "a held mood turns the song within 90 seconds");
}

#[test]
fn the_song_carries_on_into_the_next_sector() {
    use parlor_core::band::Turn;
    let mut h = hearken::Headless::new(Default::default(), Under);
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    // A seed whose song is written live.
    run.song_seed = 12_345;
    let mut score = parlor_core::Score::new();
    let mood = parlor_core::Mood::new(0.5);
    score.start_song(
        &mut h.app.ctx,
        &neon_rail::cues::SCORE,
        mood,
        song_plan(&run),
    );
    let first = score.song().expect("a live song");
    score.turn(
        &mut h.app.ctx,
        Turn {
            tension: 0.9,
            energy: 0.9,
        },
    );
    for _ in 0..200 {
        h.frame(0.05);
        score.follow(&mut h.app.ctx, mood, 0.05);
    }
    let left = score.song().unwrap();
    assert_ne!(left, first, "the song turned");
    score.stop(&mut h.app.ctx);
    // The next sector picks it up where it was left, not from the start.
    let mut next = parlor_core::Score::new();
    next.start_song_from(
        &mut h.app.ctx,
        &neon_rail::cues::SCORE,
        mood,
        song_plan(&run),
        Some(left.clone()),
    );
    assert_eq!(next.song(), Some(left));
    next.stop(&mut h.app.ctx);
}

struct Under;

impl hearken::State<parlor_core::Parlor> for Under {
    fn name(&self) -> &'static str {
        "under"
    }
    fn help(&self, _: &hearken::Ctx<parlor_core::Parlor>) -> String {
        String::new()
    }
}

/// The keys of the sounds live on the music bus.
fn music(h: &hearken::Headless<parlor_core::Parlor>) -> Vec<String> {
    let live = h.app.ctx.audio.live().into_iter();
    live.filter(|l| l.bus == hearken::Bus::MUSIC)
        .map(|l| l.key)
        .collect()
}

#[test]
fn the_tutorial_plays_its_own_song_in_place_of_the_title_music() {
    use neon_rail::cues::MUSIC_TITLE;
    let mut h = hearken::Headless::new(Default::default(), Under);
    h.app.ctx.audio.play_music(Some(MUSIC_TITLE), true);
    let lesson = neon_rail::tutorial::lesson(&mut h.app.ctx);
    h.app.ctx.push(lesson);
    for _ in 0..80 {
        h.frame(0.05);
    }
    let playing = music(&h);
    assert!(!playing.iter().any(|k| k == MUSIC_TITLE), "{playing:?}");
    assert!(
        playing.iter().any(|k| k.starts_with("band/")),
        "{playing:?}"
    );
    // Leaving the tutorial stops its song.
    h.press(hearken::Key::Escape);
    for _ in 0..80 {
        h.frame(0.05);
    }
    assert_eq!(h.app.top_name(), "under");
    let playing = music(&h);
    assert!(
        !playing.iter().any(|k| k.starts_with("band/")),
        "{playing:?}"
    );
}

#[test]
fn each_tutorial_step_has_its_mood_and_the_song_turns_to_it() {
    use neon_rail::music::{LessonMood, LessonMusic, GAP_S, HOLD_S, LESSON_MOODS};
    let mut h = hearken::Headless::new(Default::default(), Under);
    let steps = neon_rail::tutorial::lesson(&mut h.app.ctx).len();
    assert_eq!(
        LESSON_MOODS.len(),
        steps + 1,
        "a mood a step, and one for the close"
    );
    // The traffic steps tighten up to the blockade, and the close eases.
    let tension: Vec<u8> = LESSON_MOODS.iter().map(|m| m.bands.tension).collect();
    assert!(
        tension[..steps].windows(2).all(|w| w[0] <= w[1]),
        "{tension:?}"
    );
    assert_eq!(tension[steps], 0);

    // A tutorial is open, as it is whenever this music plays.
    parlor_core::songs::lesson_opened(&mut h.app.ctx);
    let mut music = LessonMusic::new();
    music.frame(&mut h.app.ctx, 0, 0.0);
    assert!(music.score().describe().is_some(), "the band plays");
    assert_eq!(music.shown(), LessonMood::at(0).bands);
    // The blockade: its layer comes in at once, and the song turns once
    // the mood has held past the gap.
    let last = steps - 1;
    music.frame(&mut h.app.ctx, last, 2.0);
    let danger = music.score().levels().last().map(|(_, level)| *level);
    assert_eq!(danger, Some(1.0));
    assert_eq!(music.shown(), LessonMood::at(0).bands, "not before the gap");
    music.frame(&mut h.app.ctx, last, GAP_S);
    music.frame(&mut h.app.ctx, last, HOLD_S);
    assert_eq!(music.shown(), LessonMood::at(last).bands);
    music.stop(&mut h.app.ctx);
    assert!(!music.score().is_playing());
}
