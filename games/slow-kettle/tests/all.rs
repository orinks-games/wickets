#[cfg(wickets_secrets)]
include!("../../../secrets/overlay/game-slow-kettle-tests.rs");

#[cfg(not(wickets_secrets))]
include!("public.rs");

// Gestures, the same with or without the overlay.
mod touch;
