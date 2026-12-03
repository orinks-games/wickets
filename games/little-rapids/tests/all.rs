#[cfg(wickets_secrets)]
include!("../../../secrets/overlay/game-little-rapids-tests.rs");

#[cfg(not(wickets_secrets))]
include!("public.rs");
