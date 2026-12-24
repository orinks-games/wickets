//! The game through its screens, as a player would meet it.

use crate::common::*;
use hearken::{Headless, Key};
use parlor_core::pace::{self, ClockState};
use parlor_core::testkit::every_action_answers;
use parlor_core::{Challenge, Pace, Period, Records};
use the_echo::play::{PLAY_NAME, TIMED_END_PAUSE};
use the_echo::progress::{RANK_BOARD, TIMED_BOARD};
use the_echo::soundcheck::SOUNDS_NAME;
use the_echo::{sound, Mode, Progress, Tuning, ID, TITLE_NAME};

#[test]
fn the_title_follows_the_standard_order() {
    let h = title();
    assert_eq!(
        h.spoken()[1..],
        ["The Echo.", "Play, evening tuning. 1 of 10."]
    );
    assert!(played(&h, sound::TITLE_MUSIC));
    assert_eq!(
        rows(&h),
        [
            "Play, evening tuning",
            "One-minute tuning",
            "Challenges, daily not played yet",
            "Practice rank",
            "Tutorial",
            "Help",
            "Sound check",
            "Records",
            "Settings",
            "Back to the parlor",
        ]
    );
}

#[test]
fn every_title_row_has_its_own_help() {
    let mut h = title();
    let n = rows(&h).len();
    h.press(Key::Home);
    for _ in 0..n {
        h.clear();
        h.press(Key::F1);
        let said = h.spoken().join(" ");
        assert!(
            !said.is_empty() && said != hearken::menu::DEFAULT_INTRO_HELP,
            "{}: {said}",
            cursor_row(&h)
        );
        h.press(Key::Down);
    }
}

#[test]
fn a_rank_opens_with_both_tones_and_the_first_pipe() {
    let (h, twin) = play(Mode::Rank);
    assert!(spoke(&h, "Evening tuning. A rank of 6 pipes, low to high."));
    assert!(spoke(
        &h,
        &format!(
            "Pipe 1 of 6, {}.",
            the_echo::rules::note_name(twin.pipes[0].note)
        )
    ));
    assert_eq!(h.played().iter().filter(|k| *k == sound::PIPE).count(), 2);
}

#[test]
fn every_key_answers_while_tuning() {
    let (mut h, _) = play(Mode::Rank);
    every_action_answers(&mut h);
}

#[test]
fn tuning_a_pipe_by_keys() {
    let (mut h, mut twin) = play(Mode::Rank);
    h.clear();
    h.press(Key::Space);
    twin.set();
    assert!(played(&h, sound::NOT_YET));
    h.clear();
    h.press(Key::H);
    twin.hint();
    let sharp = twin.pipe().off > 0;
    assert!(
        spoke(&h, if sharp { "Sharp, " } else { "Flat, " }),
        "{:?}",
        h.spoken()
    );
    assert!(spoke(&h, "That hint cost 3 points."));
    h.clear();
    h.press(Key::Up);
    twin.nudge(true);
    assert!(played(&h, sound::SLIDE));
    h.clear();
    tune_pipe(&mut h, &mut twin);
    assert!(played(&h, sound::IN_TUNE));
    assert!(spoke(&h, "In tune. 5 points."), "{:?}", h.spoken());
    assert!(spoke(&h, "Pipe 2 of 6"));
    h.clear();
    h.press(Key::S);
    h.press(Key::S);
    assert_eq!(
        h.spoken(),
        [
            "Pipe 2 of 6, wobbling, 1 of 6 in tune.",
            "Evening tuning, score 5."
        ]
    );
    h.clear();
    h.press(Key::Left);
    h.press(Key::Up);
    assert!(spoke(&h, "This pipe is in tune."));
}

#[test]
fn a_tuned_rank_plays_back_and_records_the_score() {
    let (mut h, mut twin) = play(Mode::Rank);
    tune_all(&mut h, &mut twin);
    assert!(spoke(&h, "Every pipe is in tune."));
    h.clear();
    hear_tune(&mut h);
    let notes = h.played().iter().filter(|k| *k == sound::NOTE).count();
    assert_eq!(notes, the_echo::rules::TUNE_LEN);
    assert!(played(&h, sound::RANK_TUNED));
    assert_eq!(h.app.top_name(), "pages");
    assert!(
        spoke(
            &h,
            "Rank tuned: 6 pipes, all 6 at the first try without a hint."
        ),
        "{:?}",
        h.spoken()
    );
    h.press(Key::Return);
    assert!(
        spoke(&h, "60 points, your first score."),
        "{:?}",
        h.spoken()
    );
    read_pages(&mut h);
    assert_eq!(h.app.top_name(), "results");
    let p = Progress::load(&mut h.app.ctx);
    assert_eq!((p.ranks, p.pipes, p.perfect), (1, 6, 6));
    assert_eq!(Records::best(&mut h.app.ctx, ID, RANK_BOARD), Some(60));
    h.press(Key::Escape);
    assert_eq!(h.app.top_name(), TITLE_NAME);
}

#[test]
fn the_practice_rank_has_free_hints_and_no_score() {
    let mut h = title();
    goto(&mut h, "Practice rank");
    h.press(Key::Return);
    assert_eq!(h.app.top_name(), PLAY_NAME);
    assert!(spoke(&h, "Hints are free here."));
    let (mut h, mut twin) = play(Mode::Practice);
    h.clear();
    h.press(Key::H);
    assert!(!spoke(&h, "That hint cost"));
    h.clear();
    h.press(Key::S);
    h.press(Key::S);
    assert_eq!(
        h.spoken(),
        [
            "Pipe 1 of 4, wobbling, 0 of 4 in tune.",
            "Practice rank, no score kept."
        ]
    );
    tune_all(&mut h, &mut twin);
    hear_tune(&mut h);
    assert!(spoke(&h, "Practice rank tuned. 4 pipes in tune."));
    read_pages(&mut h);
    let p = Progress::load(&mut h.app.ctx);
    assert_eq!((p.practice_ranks, p.pipes, p.ranks), (1, 4, 0));
}

#[test]
fn back_to_the_title_from_pause_does_not_count_the_rank() {
    let (mut h, mut twin) = play(Mode::Rank);
    tune_pipe(&mut h, &mut twin);
    h.press(Key::Escape);
    goto(&mut h, "Back to the title");
    h.press(Key::Return);
    assert_eq!(h.app.top_name(), TITLE_NAME);
    assert_eq!(Progress::load(&mut h.app.ctx).ranks, 0);
}

#[test]
fn a_challenge_rank_is_briefed_tuned_and_submitted() {
    let mut h = title();
    goto(&mut h, "Challenges");
    h.press(Key::Return);
    h.press(Key::Home);
    h.clear();
    h.press(Key::Return);
    assert!(
        spoke(&h, "Tonight's rank: Tune a rank of 6 pipes"),
        "{:?}",
        h.spoken()
    );
    read_pages(&mut h);
    assert_eq!(h.app.top_name(), PLAY_NAME);
    let ch = Challenge::current(&h.app.ctx, ID, Period::Daily);
    let mut twin = the_echo::challenge::Plan::for_challenge(&ch).rank();
    tune_all(&mut h, &mut twin);
    hear_tune(&mut h);
    assert!(spoke(&h, "Rank tuned: 6 pipes"), "{:?}", h.spoken());
    read_pages(&mut h);
    assert_eq!(h.app.top_name(), "results");
    assert!(parlor_core::Challenges::best(&mut h.app.ctx, &ch).is_some());
}

#[test]
fn the_tutorial_tunes_two_pipes() {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(QUIET_DAY);
    let rank = the_echo::tutorial::rank();
    let lesson = the_echo::tutorial::lesson_on(&mut h.app.ctx, rank.clone());
    h.app.ctx.push(lesson);
    h.frame(0.0);
    assert!(
        spoke(&h, "Theo's notes lie open on the cellar bench"),
        "{:?}",
        h.spoken()
    );
    let mut second = None;
    for _ in 0..4 {
        if h.app.top_name() != "lesson" || rank.with(|t| t.rank.finished()) {
            break;
        }
        let off = rank.with(|t| t.rank.pipe().off);
        let key = if off > 0 { Key::Down } else { Key::Up };
        for _ in 0..off.abs() {
            h.press(key);
            h.frame(DT);
        }
        h.press(Key::Space);
        h.frame(DT);
        if second.is_none() {
            // The game's words for the first pipe are heard before the
            // next step is said.
            assert_eq!(
                h.spoken().last().map(String::as_str),
                Some("Pipe 2 of 2, D 5.")
            );
            for _ in 0..240 {
                h.frame(DT);
            }
            second = h
                .spoken()
                .iter()
                .position(|l| l.contains("Tune the next pipe the same way."));
            assert!(second.is_some(), "{:?}", h.spoken());
        }
    }
    assert!(rank.with(|t| t.rank.finished()));
    assert_eq!(h.app.top_name(), "lesson");
    h.clear();
    for _ in 0..600 {
        if h.app.top_name() == "base" {
            break;
        }
        h.frame(DT);
    }
    // The lesson waits on its closing line for Enter.
    h.press(hearken::Key::Return);
    assert_eq!(h.app.top_name(), "base", "{:?}", h.spoken());
    // Both notes of the playback are heard before the lesson ends.
    assert_eq!(h.played().iter().filter(|k| *k == sound::NOTE).count(), 2);
    let done = h
        .spoken()
        .iter()
        .position(|l| l.starts_with("Tutorial done."))
        .unwrap();
    assert_eq!(h.spoken().len(), done + 2, "{:?}", h.spoken());
    assert!(!h.spoken()[done].contains("plays them back"));
    assert!(!h.spoken().iter().any(|l| l.contains("Both pipes")));
}

#[test]
fn keys_after_a_pipe_is_set_never_hold_the_next_step_back() {
    // F1 or the hint said over the wait after the first pipe used to push
    // the next step back by every line.
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(QUIET_DAY);
    let rank = the_echo::tutorial::rank();
    let lesson = the_echo::tutorial::lesson_on(&mut h.app.ctx, rank.clone());
    h.app.ctx.push(lesson);
    h.frame(0.0);
    let off = rank.with(|t| t.rank.pipe().off);
    let key = if off > 0 { Key::Down } else { Key::Up };
    for _ in 0..off.abs() {
        h.press(key);
        h.frame(DT);
    }
    h.press(Key::Space);
    h.frame(DT);
    assert!(
        !spoke(&h, "Tune the next pipe the same way."),
        "{:?}",
        h.spoken()
    );
    h.press(Key::F1);
    h.frame(DT);
    assert!(
        h.spoken()
            .last()
            .is_some_and(|l| l.contains("Tune the next pipe the same way.")),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn the_sound_check_plays_every_sound_by_name() {
    let mut h = title();
    goto(&mut h, "Sound check");
    h.press(Key::Return);
    assert_eq!(h.app.top_name(), SOUNDS_NAME);
    assert_eq!(rows(&h).len(), sound::catalog().len() + 1);
    for (key, meaning) in sound::catalog() {
        let label = meaning.split(':').next().unwrap();
        goto(&mut h, label);
        h.clear();
        h.press(Key::Return);
        assert!(played(&h, key), "{key}");
        assert!(h.spoken().is_empty());
    }
    h.press(Key::Escape);
    assert_eq!(h.app.top_name(), TITLE_NAME);
}

#[test]
fn every_sound_key_has_a_file() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sounds");
    for (key, _) in sound::catalog() {
        let path = root.join(format!("{key}.ogg"));
        assert!(path.exists(), "{}", path.display());
    }
}

#[test]
fn records_name_the_rank_and_the_tallies() {
    let (mut h, mut twin) = play(Mode::Rank);
    tune_all(&mut h, &mut twin);
    hear_tune(&mut h);
    read_pages(&mut h);
    h.press(Key::Escape);
    goto(&mut h, "Records");
    h.clear();
    h.press(Key::Return);
    assert!(
        spoke(&h, "Records. Evening tuning: best score 60, 1 rank tuned."),
        "{:?}",
        h.spoken()
    );
    h.press(Key::Return);
    assert!(
        spoke(
            &h,
            "Tuned so far: 6 pipes in all, 6 at the first try without a hint, and 0 practice ranks."
        ),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn keys_during_the_playback_are_answered() {
    let (mut h, mut twin) = play(Mode::Rank);
    tune_all(&mut h, &mut twin);
    h.clear();
    h.press(Key::Escape);
    assert!(
        spoke(&h, "The Echo is playing the rank back."),
        "{:?}",
        h.spoken()
    );
    assert_eq!(h.app.top_name(), PLAY_NAME);
    hear_tune(&mut h);
    assert_eq!(h.app.top_name(), "pages");
}

#[test]
fn a_not_yet_says_what_it_cost() {
    let (mut h, twin) = play(Mode::Rank);
    assert_ne!(twin.pipe().off, 0);
    h.clear();
    h.press(Key::Space);
    assert!(spoke(&h, "That try cost 2 points."), "{:?}", h.spoken());
}

#[test]
fn practice_reads_the_controls_only_to_a_newcomer() {
    let (mut h, mut twin) = play(Mode::Practice);
    assert!(spoke(&h, "Space sets it"), "{:?}", h.spoken());
    tune_all(&mut h, &mut twin);
    hear_tune(&mut h);
    read_pages(&mut h);
    h.app.ctx.push(Tuning::with_seed(Mode::Practice, SEED));
    h.clear();
    h.frame(0.0);
    assert!(spoke(&h, "F1 lists the controls."), "{:?}", h.spoken());
    assert!(!spoke(&h, "Space sets it"), "{:?}", h.spoken());
}

#[test]
fn a_challenge_replay_adds_no_pipes_to_the_totals() {
    let mut h = title();
    let ch = Challenge::current(&h.app.ctx, ID, Period::Daily);
    let mut twin = the_echo::challenge::Plan::for_challenge(&ch).rank();
    while !twin.finished() {
        let off = twin.pipe().off;
        for _ in 0..off.abs() {
            twin.nudge(off < 0);
        }
        twin.set();
    }
    the_echo::challenge::finish(&mut h.app.ctx, &ch, &twin);
    let first = Progress::load(&mut h.app.ctx);
    the_echo::challenge::finish(&mut h.app.ctx, &ch, &twin);
    let again = Progress::load(&mut h.app.ctx);
    assert_eq!(first.pipes, 6);
    assert_eq!((again.pipes, again.perfect), (first.pipes, first.perfect));
}

#[test]
fn the_tutorial_ends_promptly_when_both_pipes_are_tuned_at_once() {
    let mut h = Headless::new(Default::default(), Base);
    h.app.ctx.game.today = Some(QUIET_DAY);
    let rank = the_echo::tutorial::rank();
    let lesson = the_echo::tutorial::lesson_on(&mut h.app.ctx, rank.clone());
    h.app.ctx.push(lesson);
    h.frame(0.0);
    // Both pipes, straight away, before step 1's words are heard.
    for _ in 0..2 {
        let off = rank.with(|t| t.rank.pipe().off);
        let key = if off > 0 { Key::Down } else { Key::Up };
        for _ in 0..off.abs() {
            h.press(key);
        }
        h.press(Key::Space);
    }
    assert!(rank.with(|t| t.rank.finished()));
    wait(&mut h, 30.0);
    // The lesson waits on its closing line for Enter.
    h.press(hearken::Key::Return);
    assert_eq!(h.app.top_name(), "base", "{:?}", h.spoken());
    assert!(spoke(&h, "Tutorial done."), "{:?}", h.spoken());
}

#[test]
fn every_key_answers_in_one_minute_tuning() {
    let (mut h, _) = play(Mode::Timed);
    every_action_answers(&mut h);
}

#[test]
fn one_minute_tuning_runs_clock_tunes_endlessly_and_records_best() {
    let mut h = title();
    pace::set(&mut h.app.ctx, ID, Pace::Quick);
    pace::set_waits(&mut h.app.ctx, ID, false);
    goto(&mut h, "One-minute tuning");
    h.clear();
    h.press(Key::Return);
    assert_eq!(h.app.top_name(), PLAY_NAME);
    assert!(
        spoke(
            &h,
            "One-minute tuning. Tune as many pipes as you can in 1 minute."
        ),
        "{:?}",
        h.spoken()
    );
    assert!(spoke(&h, "Pipe 1, "), "{:?}", h.spoken());
    assert_eq!(h.played().iter().filter(|k| *k == sound::PIPE).count(), 2);

    let mut twin = the_echo::rules::Rank::timed(SEED);
    h.clear();
    h.press(Key::Left);
    assert!(spoke(&h, "One pipe at a time."), "{:?}", h.spoken());
    h.clear();
    h.press(Key::H);
    assert!(
        spoke(&h, "No hints in one-minute tuning."),
        "{:?}",
        h.spoken()
    );
    h.clear();
    h.press(Key::Space);
    twin.set();
    assert!(played(&h, sound::NOT_YET));
    assert!(!spoke(&h, "That try cost"), "{:?}", h.spoken());

    h.clear();
    tune_pipe(&mut h, &mut twin);
    assert!(played(&h, sound::IN_TUNE));
    assert!(spoke(&h, "In tune. 1 tuned."), "{:?}", h.spoken());
    assert!(spoke(&h, "Pipe 2, "), "{:?}", h.spoken());

    h.clear();
    tune_pipe(&mut h, &mut twin);
    assert!(spoke(&h, "In tune. 2 tuned."), "{:?}", h.spoken());
    assert!(spoke(&h, "Pipe 3, "), "{:?}", h.spoken());

    h.clear();
    h.press(Key::S);
    h.press(Key::S);
    assert_eq!(
        h.spoken(),
        [
            "Pipe 3, wobbling, 2 tuned, 1 minute left.",
            "One-minute tuning, 2 pipes tuned."
        ]
    );

    h.clear();
    wait(&mut h, 31.0);
    assert!(spoke(&h, "30 seconds left."), "{:?}", h.spoken());

    h.clear();
    wait(&mut h, 20.0);
    assert!(spoke(&h, "10 seconds left."), "{:?}", h.spoken());

    h.clear();
    wait(&mut h, 10.0);
    assert!(spoke(&h, "Time's up."), "{:?}", h.spoken());
    assert!(played(&h, sound::RANK_TUNED));

    wait(&mut h, TIMED_END_PAUSE + 0.5);
    assert_eq!(h.app.top_name(), "pages");
    assert!(
        spoke(&h, "Time's up. 2 pipes tuned, 1 at the first try."),
        "{:?}",
        h.spoken()
    );
    h.press(Key::Return);
    assert!(spoke(&h, "Your first best."), "{:?}", h.spoken());
    read_pages(&mut h);
    assert_eq!(h.app.top_name(), "results");

    let p = Progress::load(&mut h.app.ctx);
    assert_eq!((p.timed_runs, p.pipes, p.perfect), (1, 2, 1));
    assert_eq!(pace::best(&mut h.app.ctx, ID, TIMED_BOARD), Some(2));

    h.press(Key::Escape);
    assert_eq!(h.app.top_name(), TITLE_NAME);
    assert!(
        rows(&h).iter().any(|r| r == "One-minute tuning, best 2"),
        "{:?}",
        rows(&h)
    );
    goto(&mut h, "Records");
    h.clear();
    h.press(Key::Return);
    h.press(Key::Return);
    h.clear();
    h.press(Key::Return);
    assert!(
        spoke(&h, "One-minute tuning: best 2, 1 run played."),
        "{:?}",
        h.spoken()
    );
}

#[test]
fn one_minute_tuning_zero_pipes_records_no_best() {
    let mut h = title();
    pace::set(&mut h.app.ctx, ID, Pace::Quick);
    pace::set_waits(&mut h.app.ctx, ID, false);
    h.app.ctx.push(Tuning::with_seed(Mode::Timed, SEED));
    h.frame(0.0);
    wait(&mut h, 60.5 + TIMED_END_PAUSE);
    assert_eq!(h.app.top_name(), "pages");
    assert!(spoke(&h, "Time's up. No pipes tuned."), "{:?}", h.spoken());
    read_pages(&mut h);
    assert_eq!(h.app.top_name(), "results");
    assert_eq!(pace::best(&mut h.app.ctx, ID, TIMED_BOARD), None);
    h.press(Key::Escape);
    assert!(
        rows(&h).iter().any(|r| r == "One-minute tuning"),
        "{:?}",
        rows(&h)
    );
}

#[test]
fn one_minute_tuning_respects_pace_and_speech_hold() {
    use hearken::State;
    let mut h = title();
    pace::set(&mut h.app.ctx, ID, Pace::Relaxed);
    pace::set_waits(&mut h.app.ctx, ID, true);
    let mut screen = Tuning::with_seed(Mode::Timed, SEED);
    screen.enter(&mut h.app.ctx);
    // Opening lines hold the clock while speech is busy.
    screen.update(&mut h.app.ctx, 1.0);
    assert_eq!(screen.clock().state(), ClockState::Held);
    assert!((screen.time_left() - 60.0).abs() < 1e-6);

    // Once speech stops, Relaxed pace runs at 0.5x game time.
    h.app.ctx.stop_speech();
    screen.update(&mut h.app.ctx, 2.0);
    assert_eq!(screen.clock().state(), ClockState::Running);
    assert!((screen.time_left() - 59.0).abs() < 1e-6);
}
