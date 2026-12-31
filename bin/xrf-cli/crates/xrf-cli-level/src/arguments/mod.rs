//! Arguments of the level map commands: what a map covers and its quality, and what it shows under which weather.

mod level_map_look_arguments;
mod level_map_request_arguments;

pub(crate) use level_map_look_arguments::LevelMapLookArguments;
pub(crate) use level_map_request_arguments::LevelMapRequestArguments;
