#[cfg(wickets_secrets)]
include!("../../../secrets/overlay/game-liberty-lights.rs");

#[cfg(not(wickets_secrets))]
include!("public.rs");
