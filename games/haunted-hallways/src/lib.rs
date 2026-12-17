#[cfg(wickets_secrets)]
include!("../../../secrets/overlay/game-haunted-hallways.rs");

#[cfg(not(wickets_secrets))]
include!("public.rs");
