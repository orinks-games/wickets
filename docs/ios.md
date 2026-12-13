# Wicket's on iPhone and iPad

Wicket's builds for iOS with `hearken release --ios` (see Hearken's
`docs/ios.md` and `docs/touch.md`). This page is the gesture scheme every
screen and every game follows, so a player learns it once.
`docs/ios-testflight.md` covers TestFlight builds.

## What the phone build leaves out

- The updater: the App Store updates the app. The build carries no update
  identity, so `parlor_core::channel` reads its channel from
  `WICKETS_CHANNEL` at compile time.
- Discord status: the `discord` feature is a desktop-only dependency and
  `Parlor::discord` returns nothing on a phone.
- The portable save folder and the old-name move in `main.rs`: saves stay in
  the app's own folder, through the vault as on a computer.
- Quit: the lobby has no Quit row, and a two-finger flick down in the lobby
  says where the player is.

Nothing in the launcher or a game starts another program. A game never
writes with `std::fs`; it saves through `Records` and the vault.

## The rules

- A flick is one step. A swipe and hold repeats it for as long as it lasts.
- Gestures work anywhere on the screen. No screen has zones or buttons.
- The most common action in a game is a double tap or a one-finger flick.
- Every command in play has its own gesture. No game opens a command menu.
- A game uses few gestures. If a game needs more than the shared controls
  and two or three of its own, simplify the game's controls first.

## Gestures the engine and the shared screens own

These mean the same thing on every screen. A game never gives them another
job.

| Gesture | Menus and readers | Play |
| --- | --- | --- |
| Two-finger tap | Stop speech | Stop speech |
| Two-finger flick down, or the VoiceOver scrub | Back (Escape) | Pause (Escape) |
| Two-finger flick up | Help (F1) | Help (F1) |
| Two-finger double tap, the VoiceOver magic tap | Resume, on the pause menu | Not used: leave it free |

Menus and readers (`TouchMode::Menu`, the default for every screen): the
lobby, categories, game lists, story mode, titles, challenges, pause,
results, Settings, Help, `Pages`, a briefing.

| Gesture | Key it presses | What it does |
| --- | --- | --- |
| Flick right, flick left | Down, Up | Next and previous row or page |
| Double tap | Enter | Choose, or go on |
| Flick up, flick down | Right, Left | Change a setting, switch help topic |
| Tap | none | Read the row or page again |
| Three-finger flick up, down | Home, End | First and last row |
| Three-finger flick left, right | Page Up, Page Down | A page of rows |

A screen that reads those keys works by touch with no code of its own. A
reader also takes a tap as its repeat control: call
`parlor_core::actions::rereads(ctx, event)`.

## Gestures of the shared controls

A play screen sets `touch_mode` to `TouchMode::Play`. Its gestures then
reach `ctx.action_for(event)` as `ParlorAction`s, the same as keys and
controller buttons:

| Control | Key | Gesture |
| --- | --- | --- |
| Left, Right, Up, Down | Arrows | Flick left, right, up, down |
| Main action | Space | Double tap |
| Second action | Tab | Triple tap |
| Status | S | Tap |
| Repeat | R | Two-finger flick left |
| Hint | H | Two-finger flick right |

A flick's control also answers the same swipe and hold as repeats
(`event.is_repeat()`), and `ctx.action_held(action)` is true while it
lasts, so a game that holds an arrow to keep moving needs nothing more.
`ctx.action_released(event)` reports the lift.

Players can move any of these shared controls to another gesture in
Settings under Controls -> Touch gestures. The engine's reserved gestures
(two-finger tap, two-finger flick down, two-finger flick up) stay fixed,
and `ctx.control_name` and `ctx.control_prompt` follow the player's
bindings.

```rust
impl State<Parlor> for Run {
    fn touch_mode(&self) -> TouchMode {
        TouchMode::Play
    }
    fn handle_input(&mut self, ctx: &mut Ctx<Parlor>, event: &InputEvent) {
        match ctx.action_for(event) {
            Some(ParlorAction::Primary) => self.fire(ctx),
            Some(ParlorAction::Status) => self.status(ctx),
            _ => {}
        }
    }
}
```

## Gestures free for a game

A game that needs a command of its own reads the gesture from the event.
An unbound gesture reaches `handle_input` as itself:

```rust
if event.as_gesture() == Some(Gesture::TOUCH_AND_HOLD) && !event.is_repeat() {
    self.drop_anchor(ctx);
}
```

Free: touch and hold (`TOUCH_AND_HOLD`), three-finger tap, the three-finger
flicks, and two- and three-finger swipe and holds. Take them in that order.
A game with a number row or letter keys maps each to a control or to one of
these, or steps through the choices with flicks and picks with a double
tap. Do not rebind a shared control's gesture, and do not use the gestures
in the first table.

A game whose main action is held (charge, then let go) reads a swipe and
hold or `TOUCH_AND_HOLD`, since a double tap cannot be held.

## Wording

- Name a shared control with `ctx.control_name(action)` ("double tap") or
  `ctx.control_prompt(action)` ("Double tap"). Both follow the keyboard,
  the controller or the touch screen, whichever the player used last.
- Name a gesture of the game's own with `gesture.spoken()` mid-sentence
  ("three-finger tap") or `gesture.instruction()` at its start ("Tap with
  three fingers").
- A line written twice: `ctx.keys_or_touch("Escape pauses.", "Flick down
  with two fingers to pause.")`. `ctx.uses_touch()` is the test behind it.
- Menu help and a screen's `help` written for keys are reworded by the
  engine (Up and Down, Enter, Escape, F1, F2). That covers menus only: a
  play screen's help names its controls with `ctx.control_name`.
- `help.md`: a topic headed `## <Topic> on a touch screen` is read in
  place of `## <Topic>` on a touch screen, under the topic's own name, and
  is left out at a keyboard. Every game adds `## Controls on a touch
  screen` before `## Controls`, which stays last. Give any other topic that
  names keys a touch version the same way.
- The writing rules in `AGENTS.md` hold: the gesture and then what it does,
  one gesture a sentence. "Double tap: take the chosen count."

## Tutorials

A `Lesson` drill is a play screen: it takes the shared controls' gestures,
and a prompt built with `ctx.control_name` names the gesture. A live step
takes what its screen takes. Most lessons need no change beyond prompts
that hard-code a key.

`Step::gesture(prompt, gesture, react)` is a drill for a gesture of the
game's own. A keyboard cannot finish it, so add it only on a touch screen:

```rust
let mut lesson = Lesson::new(ID, NAME, "Intro.").step(Step::press(
    format!("{} to cast.", ctx.control_prompt(ParlorAction::Primary)),
    ParlorAction::Primary,
    |_| "Line out".to_string(),
));
if ctx.uses_touch() {
    let hold = Gesture::TOUCH_AND_HOLD;
    lesson = lesson.step(Step::gesture(
        format!("{} to drop the anchor.", hold.instruction()),
        hold,
        |_| "Anchor down".to_string(),
    ));
}
```

## Haptics

Flicks and holds tick by themselves. A game adds
`ctx.haptic(Haptic::Success)`, `Warning` or `Failure` at the moments that
matter: a catch, a hit, the end of a run. A haptic never carries meaning
alone.

## Tests

`hearken::Headless` sends gestures the way it sends keys:

```rust
let mut h = Headless::new(Default::default(), Run::new());
h.gesture(Gesture::DOUBLE_TAP);                 // one gesture
h.gesture(Gesture::HOLD_UP);                    // swipe and hold
h.frame(0.5);
h.lift(Gesture::HOLD_UP);
h.stroke(1, (60.0, 0.0), 0.08, true);           // real fingers, through the recognizer
h.app.ctx.set_uses_touch(true);                 // touch wording with no gesture
assert_eq!(h.spoken(), ["Line out"]);
```

Every game tests that each of its commands has a gesture, that its help and
tutorial name gestures after `set_uses_touch(true)`, and that a two-finger
flick down pauses. `crates/wickets/tests/touch.rs` and the gesture tests in
`crates/parlor-core/src/tutorial.rs`, `pages.rs`, `help.rs` and
`briefing.rs` are the patterns.

## Running on the Simulator

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
hearken release --ios --udid=<UDID>
```

Hearken runs `tools/prepare.py` first, which pairs the overlay with this
checkout and copies its sounds in (see AGENTS.md, "Building and playing").

`hearken release` seals the records, so it needs the seal key as a desktop
release does (`docs/releasing.md`). On a machine without the key, set
`seal = false` and take out `seal-id` in `crates/wickets/Cargo.toml` for the
Simulator build, and do not commit that.

Check what was said in `Library/Application Support/Wickets/session.log`
in the app's data folder
(`xcrun simctl get_app_container <UDID> net.orinks.wickets data`), not on
the screen. If the Simulator's sound device stops the app, launch with
`SIMCTL_CHILD_ECHO_PARLOR_AUDIO_BACKEND=silent` and
`SIMCTL_CHILD_ECHO_PARLOR_NO_SPEECH=1`.

## The icon and launch screen

`crates/wickets/ios/icon.png` is a plain placeholder, since Wicket's has no
artwork yet. The launch screen is the system's plain one.
