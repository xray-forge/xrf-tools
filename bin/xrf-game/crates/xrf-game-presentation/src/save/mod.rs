//! Saves and loads as play shows them: the job that encodes and writes a save off the loop's thread with the frame shown
//! as its thumbnail, the saves put in place on their way, and the listing the saves window shows with its thumbnails.

pub(crate) mod game_load_flight;
pub(crate) mod game_save_entry;
pub(crate) mod game_save_job;
pub(crate) mod game_save_thumbnail;
