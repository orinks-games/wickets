//! Touch-screen wording for lines written with keys.

use hearken::touch::{Gesture, Tuning};
use hearken::{Ctx, InputEvent};
use parlor_core::{Parlor, ParlorAction};

/// On a touch screen: wraps the box at the Wish Desk while held, as
/// holding the main key does.
pub const WRAP_GESTURE: Gesture = Gesture::TOUCH_AND_HOLD;

/// `line` as said on a touch screen: the wrap, help and pause named by
/// their gestures. Unchanged on a keyboard or controller.
pub fn words(ctx: &Ctx<Parlor>, line: String) -> String {
    if !ctx.uses_touch() {
        return line;
    }
    let hold = format!("Hold {} to wrap", ctx.control_name(ParlorAction::Primary));
    let touch_hold = format!("{} to wrap", WRAP_GESTURE.instruction());
    line.replace(&hold, &touch_hold)
        .replace(
            "shakes, hold it to wrap.",
            &format!("shakes. {touch_hold}."),
        )
        .replace("let go sooner to stop", "lift sooner to stop")
        .replace("Let go early", "Lift early")
        .replace(
            "F1 explains the keys.",
            "A two-finger flick up explains the gestures.",
        )
        .replace(", Escape pauses.", ", a two-finger flick down pauses.")
        .replace("Escape pauses.", "A two-finger flick down pauses.")
}

/// How late a double tap reaches the game after the finger lifts: the
/// recognizer waits that long for a third tap. A bell on it is judged on
/// the beat the player tapped.
pub fn lag(event: &InputEvent) -> f64 {
    if event.as_gesture() == Some(Gesture::DOUBLE_TAP) {
        Tuning::default().double_tap_seconds
    } else {
        0.0
    }
}
