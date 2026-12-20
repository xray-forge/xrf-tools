//! The game's flow with no window: the server opening, moving and stopping games and preloading levels, the simulation
//! it runs, the notices it gives whoever shows the game, and the stage the flow stands at.

pub(crate) mod game_flow_stage;
pub(crate) mod game_server;
pub(crate) mod game_server_entered;
pub(crate) mod game_server_notice;
pub(crate) mod game_server_opened;
pub(crate) mod game_server_preloaded;
pub(crate) mod game_server_wake;
pub(crate) mod game_simulation;
