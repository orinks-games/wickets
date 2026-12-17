#[cfg(wickets_secrets)]
include!("../../../secrets/overlay/game-haunted-hallways-tests.rs");

#[cfg(not(wickets_secrets))]
include!("public.rs");
