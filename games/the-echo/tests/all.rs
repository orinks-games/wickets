#[cfg(wickets_secrets)]
include!("../../../secrets/overlay/game-the-echo-tests.rs");

#[cfg(not(wickets_secrets))]
include!("public.rs");
