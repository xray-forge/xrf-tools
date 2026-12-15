//! Saves and loads as play asks for them: the job that encodes and writes a save off the loop's thread, the listing of
//! the saves directory, and the asks and answers of the console lines and the saves window.

pub(crate) mod game_load_answer;
pub(crate) mod game_load_ask;
pub(crate) mod game_load_flight;
pub(crate) mod game_load_outcome;
pub(crate) mod game_save_answer;
pub(crate) mod game_save_ask;
pub(crate) mod game_save_delete_answer;
pub(crate) mod game_save_delete_ask;
pub(crate) mod game_save_entry;
pub(crate) mod game_save_job;
pub(crate) mod game_save_listing;
pub(crate) mod game_save_loaded;
pub(crate) mod game_save_read_answer;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_thumbnail;
pub(crate) mod game_save_writing;
pub(crate) mod game_save_written;
pub(crate) mod game_saves;
pub(crate) mod game_saves_listed;
