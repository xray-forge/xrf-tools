//! Session of a game: its load request, the state opened before the loop steps, its input (`read`) and its recording
//! (`record`).

pub(crate) mod derived_navigation_mesh;
pub(crate) mod derived_physics;
pub(crate) mod game_level_loader;
pub(crate) mod game_level_session;
pub(crate) mod game_load_request;
pub(crate) mod game_load_source;
pub(crate) mod game_recording_request;
pub(crate) mod game_session;
pub(crate) mod game_session_opening;
pub(crate) mod game_session_parts;
pub(crate) mod game_session_request;
pub(crate) mod read;
pub(crate) mod record;
