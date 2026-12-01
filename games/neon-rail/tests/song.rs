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
