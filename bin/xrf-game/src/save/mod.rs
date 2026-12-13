//! Saves and loads: the session's origin a save names, the copy of the state taken between ticks, the job that encodes
//! and writes it off the loop's thread, and the load that reads a save back in place and proves its digest.

pub(crate) mod game_load_answer;
pub(crate) mod game_load_ask;
pub(crate) mod game_load_flight;
pub(crate) mod game_load_outcome;
pub(crate) mod game_save_answer;
pub(crate) mod game_save_ask;
pub(crate) mod game_save_codec;
pub(crate) mod game_save_context;
pub(crate) mod game_save_delete_answer;
pub(crate) mod game_save_delete_ask;
pub(crate) mod game_save_entry;
pub(crate) mod game_save_job;
pub(crate) mod game_save_listing;
pub(crate) mod game_save_load;
pub(crate) mod game_save_loaded;
pub(crate) mod game_save_proof;
pub(crate) mod game_save_read_answer;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_round_trip;
pub(crate) mod game_save_snapshot;
pub(crate) mod game_save_thumbnail;
pub(crate) mod game_save_writing;
pub(crate) mod game_save_written;
pub(crate) mod game_saves;
pub(crate) mod game_saves_listed;
