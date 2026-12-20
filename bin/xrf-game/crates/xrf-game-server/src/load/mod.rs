//! A load's progress by stage as the simulation reads it, which whoever shows the load follows, the parts a run showing
//! the game reads beside it, the load that holds the game until both have ended, the thread each load reads on, a new
//! game's opening, a level change, a level preloaded while the game plays and a save put in place.

pub(crate) mod game_load;
pub(crate) mod game_load_id;
pub(crate) mod game_load_kind;
pub(crate) mod game_load_parts;
pub(crate) mod game_load_progress;
pub(crate) mod game_load_stage;
pub(crate) mod game_load_stage_state;
pub(crate) mod game_load_thread;
pub(crate) mod game_load_work;
pub(crate) mod opening;
pub(crate) mod preload;
pub(crate) mod restore;
pub(crate) mod travel;
