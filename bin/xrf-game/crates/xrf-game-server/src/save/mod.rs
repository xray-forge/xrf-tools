//! A run's saves, from the state's saved form to a file and back: the snapshot a save copies between ticks, the origin
//! its header names, the codec of a whole save file, the load that puts a save in place and proves its digest, and the
//! round trip that checks a replay's state survives one; and what a run does with them: the store with its writes, reads
//! and listings, the job saving the running game with the frame a run showing it gives as its thumbnail, how a listed
//! save is told to a person, and the answers of the save commands.

pub(crate) mod game_load_answer;
pub(crate) mod game_load_outcome;
pub(crate) mod game_save_answer;
pub(crate) mod game_save_codec;
pub(crate) mod game_save_context;
pub(crate) mod game_save_delete_answer;
pub(crate) mod game_save_frame;
pub(crate) mod game_save_job;
pub(crate) mod game_save_listing;
pub(crate) mod game_save_load;
pub(crate) mod game_save_loaded;
pub(crate) mod game_save_proof;
pub(crate) mod game_save_read;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_round_trip;
pub(crate) mod game_save_snapshot;
pub(crate) mod game_save_writing;
pub(crate) mod game_save_written;
pub(crate) mod game_saves_listed;
pub(crate) mod game_server_saves;
