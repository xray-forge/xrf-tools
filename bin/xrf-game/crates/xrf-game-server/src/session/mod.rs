//! A game's session, opened before its loop steps: what a load asks for, the state opened on its level over what was
//! read (`read/`), the recording it writes or replays (`record/`), and the levels it moves to.

pub(crate) mod game_level_loader;
pub(crate) mod game_level_session;
pub(crate) mod game_load_request;
pub(crate) mod game_load_source;
pub(crate) mod game_recording_request;
pub(crate) mod game_session;
pub(crate) mod game_session_opening;
pub(crate) mod game_session_parts;
pub(crate) mod read;
pub(crate) mod record;
