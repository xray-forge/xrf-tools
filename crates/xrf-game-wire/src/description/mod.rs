//! The game's machine-readable description of its command line, environment variables, console commands, settings,
//! reads, script API and definitions, with the digest that identifies it.

pub(crate) mod console;
pub(crate) mod definition;
pub(crate) mod field;
pub(crate) mod game_availability;
pub(crate) mod game_description;
pub(crate) mod game_description_digest;
pub(crate) mod game_environment_variable_description;
pub(crate) mod game_read_description;
pub(crate) mod launch;
pub(crate) mod script;
pub(crate) mod setting;
