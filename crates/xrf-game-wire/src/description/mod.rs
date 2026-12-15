//! The game's machine-readable account of its own interfaces (`GameDescription`), a section each: the command line it
//! starts with and its console's commands, with the digest a bridge compares one build's by.

pub(crate) mod game_console_command_availability;
pub(crate) mod game_console_command_description;
pub(crate) mod game_console_description;
pub(crate) mod game_description;
pub(crate) mod game_description_digest;
pub(crate) mod game_launch_description;
pub(crate) mod game_launch_option_description;
pub(crate) mod game_launch_verb_description;
