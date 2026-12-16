//! A save file from the state's saved form and back: the snapshot a save copies between ticks, the origin its header
//! names, the codec of a whole file, the load that puts a save in place and proves its digest, and the round trip that
//! checks a replay's state survives one.

pub(crate) mod game_save_codec;
pub(crate) mod game_save_context;
pub(crate) mod game_save_load;
pub(crate) mod game_save_proof;
pub(crate) mod game_save_round_trip;
pub(crate) mod game_save_snapshot;
