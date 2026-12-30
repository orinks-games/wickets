//! Headless speech-routing and silence-key contract tests using Hearken's
//! shared `Headless` contract helpers.

use hearken::{Headless, Key};
use parlor_core::{Parlor, ParlorData};
use wickets::Lobby;

#[test]
fn lobby_silence_key_transition_and_event_routing_contract() {
    let mut h = Headless::<Parlor>::new(ParlorData::default(), Lobby::new());
    h.assert_silence_key();

    // Selecting the first lobby row opens the next screen and speaks on enter.
    h.assert_transition_speaks(|app| app.press(Key::Return));
    h.assert_silence_key();
    h.assert_event_speech_routing();
}
