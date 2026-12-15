//! The game's launch plan: what its command line's verb asks a run to be, read once and judged in one place, so `main`
//! and the run match on a value in which options that cannot go together have no place.

pub(crate) mod game_development_option;
pub(crate) mod game_launch_endpoint;
pub(crate) mod game_launch_plan;
pub(crate) mod game_launch_plan_read;
pub(crate) mod game_launch_run;
pub(crate) mod game_replay_mode;
pub(crate) mod game_replay_plan;
pub(crate) mod game_window_options;
