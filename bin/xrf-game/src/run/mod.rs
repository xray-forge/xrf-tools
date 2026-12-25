//! The game's runs on a tree: which one the command line asks for (`game_run`), each in a file of its own, in a window
//! or with none, and how one ends (`game_exit`).

pub(crate) mod game_exit;
pub(crate) mod game_run;
pub(crate) mod headless;
pub(crate) mod windowed;
