//! A run's saves and the answers of the save commands: the store with its writes, reads and listings, the job saving
//! the running game with the frame a run showing it gives as its thumbnail, loading, listing and deleting saves, how a
//! listed save is told to a person, and what a save put in place says of itself.

pub(crate) mod game_load_answer;
pub(crate) mod game_load_outcome;
pub(crate) mod game_save_answer;
pub(crate) mod game_save_delete_answer;
pub(crate) mod game_save_frame;
pub(crate) mod game_save_job;
pub(crate) mod game_save_listing;
pub(crate) mod game_save_loaded;
pub(crate) mod game_save_read;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_writing;
pub(crate) mod game_save_written;
pub(crate) mod game_saves_listed;
pub(crate) mod game_server_saves;
