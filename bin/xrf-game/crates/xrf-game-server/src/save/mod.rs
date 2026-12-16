//! The asks of the save commands and their answers: saving the running game, loading, listing and deleting saves, and
//! how a listed save is told to a person, with what a save put in place says of itself.

pub(crate) mod game_load_answer;
pub(crate) mod game_load_ask;
pub(crate) mod game_load_outcome;
pub(crate) mod game_save_answer;
pub(crate) mod game_save_ask;
pub(crate) mod game_save_delete_answer;
pub(crate) mod game_save_delete_ask;
pub(crate) mod game_save_listing;
pub(crate) mod game_save_loaded;
pub(crate) mod game_save_restored;
pub(crate) mod game_save_written;
pub(crate) mod game_saves_listed;
