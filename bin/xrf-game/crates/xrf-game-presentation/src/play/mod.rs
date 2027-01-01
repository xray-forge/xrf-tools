//! Play cycle on the main thread: the flow, the running game with its levels, the frame loop and its timing.

pub(crate) mod game_arrival_preload;
pub(crate) mod game_cursor;
pub(crate) mod game_flow;
pub(crate) mod game_followed_restores;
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
