//! Saves and loads as play asks for them: the job that encodes and writes a save off the loop's thread, the reads and
//! loads on their way, and the listing the saves window shows with its thumbnails.

pub(crate) mod game_load_flight;
pub(crate) mod game_save_entry;
pub(crate) mod game_save_job;
pub(crate) mod game_save_read_answer;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_thumbnail;
pub(crate) mod game_save_writing;
pub(crate) mod game_saves;
