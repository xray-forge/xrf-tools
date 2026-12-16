//! A new game's opening on its own thread: the run's host built once, the spawn read, then the session opened, with the
//! parts a run showing the game reads beside each step.

pub(crate) mod game_opened;
pub(crate) mod game_opened_session;
pub(crate) mod game_opening;
pub(crate) mod game_opening_request;
pub(crate) mod game_opening_start;
pub(crate) mod game_run_host;
