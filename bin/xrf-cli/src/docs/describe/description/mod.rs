//! Description of the CLI: its groups, commands and arguments, read from their clap definitions.

mod argument_description;
mod argument_value_description;
mod cli_description;
mod command_description;
mod group_description;
mod required_choice_description;

pub(super) use argument_description::ArgumentDescription;
pub(super) use cli_description::CliDescription;
pub(super) use command_description::CommandDescription;
pub(super) use group_description::GroupDescription;
