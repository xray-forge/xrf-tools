//! Saves of the run: writing, reading, listing and deleting them, and the answers of the save commands. `file` holds
//! the format of a save.

pub(crate) mod file;
pub(crate) mod game_load_answer;
pub(crate) mod game_load_outcome;
pub(crate) mod game_save_answer;
pub(crate) mod game_save_delete_answer;
pub(crate) mod game_save_frame;
pub(crate) mod game_save_job;
pub(crate) mod game_save_listing;
pub(crate) mod game_save_load_report;
pub(crate) mod game_save_loading;
pub(crate) mod game_save_loads;
pub(crate) mod game_save_queue;
pub(crate) mod game_save_read;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_writing;
pub(crate) mod game_save_written;
pub(crate) mod game_saves_listed;
pub(crate) mod game_server_saves;
