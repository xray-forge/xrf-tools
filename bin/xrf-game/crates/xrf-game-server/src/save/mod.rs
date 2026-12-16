//! A run's saves: the store with its writes, reads and listings, the job saving the running game with the frame a run
//! showing it gives as its thumbnail, how a listed save and one put in place are told to a person, and the answers of
//! the save commands. What a save file holds and how the state becomes one and comes back is `file/`.

pub(crate) mod file;
pub(crate) mod game_load_answer;
pub(crate) mod game_load_outcome;
pub(crate) mod game_save_answer;
pub(crate) mod game_save_delete_answer;
pub(crate) mod game_save_frame;
pub(crate) mod game_save_job;
pub(crate) mod game_save_listing;
pub(crate) mod game_save_load_report;
pub(crate) mod game_save_read;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_writing;
pub(crate) mod game_save_written;
pub(crate) mod game_saves_listed;
pub(crate) mod game_server_saves;
