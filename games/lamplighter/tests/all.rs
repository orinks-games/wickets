#[cfg(wickets_secrets)]
include!("../../../secrets/overlay/game-lamplighter-tests.rs");

#[cfg(not(wickets_secrets))]
include!("public.rs");
