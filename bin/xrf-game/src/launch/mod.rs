//! The game's launch plan: what its command line's verb asks for, read once and judged in one place, so the process and
//! the runs match on values in which options that cannot go together have no place.

pub(crate) mod game_console_plan;
pub(crate) mod game_launch_answer;
pub(crate) mod game_launch_plan;
pub(crate) mod game_launch_plan_read;
pub(crate) mod game_launch_run;
pub(crate) mod game_replay_mode;
pub(crate) mod game_replay_plan;
pub(crate) mod game_tree_options;
pub(crate) mod windowed;
