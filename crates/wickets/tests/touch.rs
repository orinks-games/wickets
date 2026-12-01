//! The launcher on a touch screen: the lobby, a category, a game list and
//! a game's title, by gesture alone.

use hearken::touch::Gesture;
use hearken::Headless;
use parlor_core::menus::rows_of;
use parlor_core::{Date, Parlor, ParlorData};
use wickets::Lobby;

fn lobby() -> Headless<Parlor> {
    let data = ParlorData {
        today: Some(Date::new(2027, 6, 10)),
        ..Default::default()
    };
    let mut h = Headless::new(data, Lobby::new());
    h.frame(0.0);
    h
}

/// Flicks to the row that starts with `label` and double taps it.
fn choose(h: &mut Headless<Parlor>, label: &str) {
    let rows = rows_of(&h.app.top_lines());
    let at = rows
        .iter()
        .position(|r| r.starts_with(label))
        .unwrap_or_else(|| panic!("no {label} in {rows:?}"));
    h.gesture(Gesture::THREE_FINGER_FLICK_UP);
    for _ in 0..at {
        h.gesture(Gesture::FLICK_RIGHT);
    }
    h.gesture(Gesture::DOUBLE_TAP);
}

#[test]
fn flicks_move_and_a_tap_reads_the_row_again() {
    let mut h = lobby();
    h.clear();
    h.gesture(Gesture::FLICK_RIGHT);
    let moved = h.spoken();
    assert_eq!(moved.len(), 1, "{moved:?}");
    h.clear();
    h.gesture(Gesture::TAP);
    assert_eq!(h.spoken(), moved);
    h.clear();
    h.gesture(Gesture::FLICK_LEFT);
    assert_ne!(h.spoken(), moved);
}

#[test]
fn a_double_tap_opens_and_a_two_finger_flick_down_goes_back() {
    let mut h = lobby();
    let lobby_name = h.app.top_name();
    choose(&mut h, "Play");
    assert_ne!(h.app.top_name(), lobby_name);
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), lobby_name);
}

#[test]
fn a_two_finger_flick_up_reads_the_rows_help() {
    let mut h = lobby();
    h.gesture(Gesture::THREE_FINGER_FLICK_UP);
    h.clear();
    h.gesture(Gesture::TWO_FINGER_FLICK_UP);
    assert_eq!(
        h.spoken(),
        ["Browse games by category and pick something to play."]
    );
}

#[test]
fn gestures_reach_a_games_title_from_the_lobby() {
    let mut h = lobby();
    choose(&mut h, "Play");
    let category = rows_of(&h.app.top_lines())[0].clone();
    h.gesture(Gesture::THREE_FINGER_FLICK_UP);
    h.gesture(Gesture::DOUBLE_TAP);
    let listed = h.app.top_name();
    h.gesture(Gesture::THREE_FINGER_FLICK_UP);
    h.gesture(Gesture::DOUBLE_TAP);
    let title = h.app.top_name();
    assert!(
        wickets::games().iter().any(|g| g.title_name() == title),
        "{category}: {listed} opened {title}"
    );
    h.gesture(Gesture::TWO_FINGER_FLICK_DOWN);
    assert_eq!(h.app.top_name(), listed);
}
