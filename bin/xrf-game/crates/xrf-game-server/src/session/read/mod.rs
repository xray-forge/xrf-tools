//! What the simulation reads to open a session: the recording first, then the new game's start beside the level's
//! physics and AI map, each stage told to an observer.

pub(crate) mod game_session_read;
pub(crate) mod game_session_read_context;
pub(crate) mod game_session_read_observer;
pub(crate) mod game_session_read_stage;
pub(crate) mod game_session_recording;
