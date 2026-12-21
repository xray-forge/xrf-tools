//! The play cycle on the main thread: the flow between no game, the menu, a load and a game played, the running game
//! and the levels its view holds, the window's first show, the cursor, the frame loop over the layers and its timing,
//! and how play ended.

pub(crate) mod game_arrival_preload;
pub(crate) mod game_cursor;
pub(crate) mod game_flow;
pub(crate) mod game_level_distance;
pub(crate) mod game_level_distances;
pub(crate) mod game_level_streaming_band;
pub(crate) mod game_level_streaming_policy;
pub(crate) mod game_level_streaming_state;
pub(crate) mod game_play;
pub(crate) mod game_preloaded_level;
pub(crate) mod game_quit_reason;
pub(crate) mod game_run_end;
pub(crate) mod game_running;
pub(crate) mod game_startup;
pub(crate) mod game_streamed_level;
pub(crate) mod timing;
