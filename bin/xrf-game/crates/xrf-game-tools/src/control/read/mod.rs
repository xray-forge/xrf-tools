//! The reads the control endpoint answers, each declared once: its name, what it answers, what it takes and what it
//! runs, listed in one place that the game's description and the dispatch of a `read` request both go by.

pub(crate) mod declared;
pub(crate) mod game_read_declaration;
pub(crate) mod game_read_entry;
pub(crate) mod game_read_line;
pub(crate) mod game_read_reply;
pub(crate) mod game_reads;
