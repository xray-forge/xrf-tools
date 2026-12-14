//! Saves and loads of the state: the session's origin a save names, the copy of the state taken between ticks, the
//! codec that writes and reads it, the load that reads a save back in place and proves its digest, and the round trip
//! that checks a replay's state survives one.

pub(crate) mod game_save_codec;
pub(crate) mod game_save_context;
pub(crate) mod game_save_load;
pub(crate) mod game_save_proof;
pub(crate) mod game_save_round_trip;
pub(crate) mod game_save_snapshot;
