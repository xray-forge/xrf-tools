//! A load's progress by stage as the simulation reads it, which whoever shows the load follows, the parts a run showing
//! the game reads beside it, the hold that keeps a load unsettled until both have ended, and a new game's opening.

pub(crate) mod game_load_hold;
pub(crate) mod game_load_id;
pub(crate) mod game_load_parts;
pub(crate) mod game_load_progress;
pub(crate) mod game_load_stage;
pub(crate) mod game_load_stage_state;
pub(crate) mod opening;
