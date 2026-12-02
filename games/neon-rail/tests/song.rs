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
    assert!(song_plan(&Run::challenge(Loadout::default(), 0)).unwrap().live);
}

#[test]
fn the_song_turns_only_when_the_mood_holds() {
    use neon_rail::music::{Director, GAP_S, HOLD_S};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    let mut director = Director::new(&run);
    let calm = director.shown();
    // Past the gap since the song started.
    assert!(director.update(&run, GAP_S + 1.0).is_none(), "nothing changed");
    // A blip of stress, gone before it holds: no turn.
    run.stress = neon_rail::rules::MAX_STRESS;
    assert!(director.update(&run, HOLD_S / 2.0).is_none());
    run.stress = 0;
    assert!(director.update(&run, 0.1).is_none());
    // Stress that holds turns the song darker.
    run.stress = neon_rail::rules::MAX_STRESS;
    assert!(director.update(&run, 0.1).is_none());
    let turn = director.update(&run, HOLD_S).expect("a held mood turns the song");
    assert!(turn.tension >= 0.5, "{turn:?}");
    assert_ne!(director.shown(), calm);
    // Easing at once does not turn it back inside the gap.
    run.stress = 0;
    assert!(director.update(&run, HOLD_S + 1.0).is_none());
    assert!(director.update(&run, GAP_S).is_some(), "after the gap it does");
}

#[test]
fn a_steady_run_still_turns_its_song() {
    use neon_rail::music::{Director, DRIFT_S};
    let mut run = Run::roguelite(Mode::BlackSky, Loadout::default(), 0, Rng::seeded(2));
    run.current_sector = Some(0);
    let mut director = Director::new(&run);
    let calm = director.shown();
    // The same mood for a long while: it turns anyway, in that mood.
    assert!(director.update(&run, DRIFT_S - 1.0).is_none());
    assert!(director.update(&run, 1.0).is_some(), "a steady mood still moves on");
    assert_eq!(director.shown(), calm);
    // A new sector turns it as it begins, gap or no gap.
    assert!(director.update(&run, 1.0).is_none());
    run.current_sector = Some(1);
    assert!(director.update(&run, 0.1).is_some(), "a new sector turns the song");
    assert!(director.update(&run, 0.1).is_none());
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
    live.filter(|l| l.bus == hearken::Bus::MUSIC).map(|l| l.key).collect()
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
    assert!(playing.iter().any(|k| k.starts_with("band/")), "{playing:?}");
    // Leaving the tutorial stops its song.
    h.press(hearken::Key::Escape);
    for _ in 0..80 {
        h.frame(0.05);
    }
    assert_eq!(h.app.top_name(), "under");
    let playing = music(&h);
    assert!(!playing.iter().any(|k| k.starts_with("band/")), "{playing:?}");
}

#[test]
fn each_tutorial_step_has_its_mood_and_the_song_turns_to_it() {
    use neon_rail::music::{LessonMood, LessonMusic, GAP_S, HOLD_S, LESSON_MOODS};
    let mut h = hearken::Headless::new(Default::default(), Under);
    let steps = neon_rail::tutorial::lesson(&mut h.app.ctx).len();
    assert_eq!(LESSON_MOODS.len(), steps + 1, "a mood a step, and one for the close");
    // The traffic steps tighten up to the blockade, and the close eases.
    let tension: Vec<u8> = LESSON_MOODS.iter().map(|m| m.bands.tension).collect();
    assert!(tension[..steps].windows(2).all(|w| w[0] <= w[1]), "{tension:?}");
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
